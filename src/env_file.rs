use std::{collections::HashMap, fs, path::Path};

fn assignment(record: &str) -> Option<(&str, &str)> {
    let record = record.trim();
    if record.starts_with('#') {
        return None;
    }
    let (key, value) = record.split_once('=')?;
    Some((key.trim(), value.trim()))
}

fn after_closing_quote(line: &str, quote: char) -> Option<&str> {
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        if c == quote {
            return Some(chars.as_str().trim_start());
        }
        if c == '\\' {
            chars.next();
        }
    }
    None
}

/// Keep quoted assignments intact, including newlines, escapes and any lines
/// that look like other settings. Compose must see the original quoting when
/// the value is written back, especially for literal dollar signs.
fn records(contents: &str) -> anyhow::Result<Vec<&str>> {
    let mut records = Vec::new();
    let mut lines = contents.split_inclusive('\n');
    let mut start = 0;
    while let Some(line) = lines.next() {
        let mut end = start + line.len();
        if let Some((key, value)) = assignment(line)
            && let Some(quote @ ('\'' | '"')) = value.chars().next()
        {
            let mut part = &value[1..];
            let tail = loop {
                if let Some(tail) = after_closing_quote(part, quote) {
                    break tail;
                }
                part = lines
                    .next()
                    .ok_or_else(|| anyhow::anyhow!("Unterminated quoted value for {key}"))?;
                end += part.len();
            };
            anyhow::ensure!(
                tail.is_empty() || tail.starts_with('#'),
                "Unexpected text after quoted value for {key}"
            );
        }
        records.push(contents[start..end].trim_end_matches(['\r', '\n']));
        start = end;
    }
    Ok(records)
}

/// A closing quote can be followed by whitespace or a comment. Quoted
/// whitespace is part of the password, so only adjacent quotes are empty.
pub fn is_empty_value(value: &str) -> bool {
    value.is_empty() || value.starts_with("''") || value.starts_with("\"\"")
}

/// Parses a `KEY=value` env file into a map, skipping blank lines and
/// comments. Used to seed prompts with the current value and to read values
/// back out (e.g. before overwriting `IMAGE_TAG`).
pub fn read_all(path: impl AsRef<Path>) -> anyhow::Result<HashMap<String, String>> {
    let contents = fs::read_to_string(path)?;

    Ok(records(&contents)?
        .into_iter()
        .filter_map(assignment)
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect())
}

pub fn read_value(path: impl AsRef<Path>, key: &str) -> anyhow::Result<Option<String>> {
    Ok(read_all(path)?.remove(key))
}

/// Replaces (or appends) `KEY=value` lines, leaving every other line -
/// comments, ordering, unrelated settings - untouched.
pub fn apply_values(contents: &str, updates: &[(&str, &str)]) -> anyhow::Result<String> {
    let mut lines: Vec<String> = records(contents)?.into_iter().map(str::to_owned).collect();

    for (key, value) in updates {
        match lines
            .iter_mut()
            .find(|line| assignment(line).is_some_and(|(name, _)| name == *key))
        {
            Some(line) => *line = format!("{key}={value}"),
            None => lines.push(format!("{key}={value}")),
        }
    }

    let mut rendered = lines.join("\n");
    rendered.push('\n');
    Ok(rendered)
}

/// Replaces (or appends) `KEY=value` lines in an env file in place.
pub fn set_values(path: impl AsRef<Path>, updates: &[(&str, &str)]) -> anyhow::Result<()> {
    let contents = fs::read_to_string(&path)?;
    fs::write(path, apply_values(&contents, updates)?)?;
    Ok(())
}

/// Deletes `KEY=value` lines for the given keys, leaving every other line
/// untouched. Keys that aren't present are a no-op.
pub fn remove_keys(path: impl AsRef<Path>, keys: &[&str]) -> anyhow::Result<()> {
    let contents = fs::read_to_string(&path)?;
    let rendered = records(&contents)?
        .into_iter()
        .filter(|line| !assignment(line).is_some_and(|(name, _)| keys.contains(&name)))
        .collect::<Vec<_>>()
        .join("\n");
    let mut rendered = rendered;
    rendered.push('\n');
    fs::write(path, rendered)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoted_values_keep_escapes_and_do_not_create_extra_keys() -> anyhow::Result<()> {
        let contents = concat!(
            "# EXAMPLE='ignored\n",
            "PASSWORD=\"one\\\"two\nIMAGE_TAG=fake\n# Three\" # comment\n",
            "IMAGE_TAG=real\n"
        );
        let dir = tempfile::tempdir()?;
        let path = dir.path().join(".env");
        fs::write(&path, contents)?;
        let fields = read_all(&path)?;
        assert_eq!(fields.len(), 2);
        assert_eq!(
            fields["PASSWORD"],
            "\"one\\\"two\nIMAGE_TAG=fake\n# Three\" # comment"
        );
        assert_eq!(fields["IMAGE_TAG"], "real");
        assert_eq!(
            apply_values(contents, &[("IMAGE_TAG", "new")])?,
            contents.replace("IMAGE_TAG=real", "IMAGE_TAG=new")
        );
        assert_eq!(
            apply_values(contents, &[("PASSWORD", "replacement")])?,
            "# EXAMPLE='ignored\nPASSWORD=replacement\nIMAGE_TAG=real\n"
        );
        remove_keys(&path, &["IMAGE_TAG"])?;
        assert_eq!(
            fs::read_to_string(path)?,
            contents.replace("IMAGE_TAG=real\n", "")
        );
        Ok(())
    }

    #[test]
    fn incomplete_quotes_fail_before_any_write_without_exposing_the_value() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join(".env");
        let contents = "PASSWORD='private\nIMAGE_TAG=old\n";
        fs::write(&path, contents)?;
        let error = read_all(&path).unwrap_err().to_string();
        assert!(error.contains("PASSWORD"));
        assert!(!error.contains("private"));
        assert!(set_values(&path, &[("IMAGE_TAG", "new")]).is_err());
        assert_eq!(fs::read_to_string(&path)?, contents);
        Ok(())
    }

    #[test]
    fn replaces_an_existing_key_in_place_and_leaves_others_untouched() {
        let path =
            std::env::temp_dir().join(format!("hydra-env-file-test-{}-a.env", std::process::id()));
        fs::write(
            &path,
            "HOSTNAME=localhost\nIMAGE_TAG=old\nSSL_ENABLED=false\n",
        )
        .unwrap();

        set_values(&path, &[("IMAGE_TAG", "new")]).unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(
            contents,
            "HOSTNAME=localhost\nIMAGE_TAG=new\nSSL_ENABLED=false\n"
        );

        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn appends_the_key_when_it_is_missing() {
        let path =
            std::env::temp_dir().join(format!("hydra-env-file-test-{}-b.env", std::process::id()));
        fs::write(&path, "HOSTNAME=localhost\n").unwrap();

        set_values(&path, &[("IMAGE_TAG", "new")]).unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "HOSTNAME=localhost\nIMAGE_TAG=new\n");

        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn reads_an_existing_value() {
        let path =
            std::env::temp_dir().join(format!("hydra-env-file-test-{}-c.env", std::process::id()));
        fs::write(&path, "HOSTNAME=localhost\nIMAGE_TAG=abc123\n").unwrap();

        let value = read_value(&path, "IMAGE_TAG").unwrap();

        assert_eq!(value, Some("abc123".to_string()));
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn reads_none_for_a_missing_key() {
        let path =
            std::env::temp_dir().join(format!("hydra-env-file-test-{}-d.env", std::process::id()));
        fs::write(&path, "HOSTNAME=localhost\n").unwrap();

        let value = read_value(&path, "IMAGE_TAG").unwrap();

        assert_eq!(value, None);
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn removes_matching_keys_and_leaves_others_untouched() {
        let path =
            std::env::temp_dir().join(format!("hydra-env-file-test-{}-f.env", std::process::id()));
        fs::write(&path, "HOSTNAME=localhost\nAQUILA_ACTION_GLS_IDENTIFIER=gls-action\nAQUILA_ACTION_GLS_TOKEN=secret\n").unwrap();

        remove_keys(
            &path,
            &["AQUILA_ACTION_GLS_IDENTIFIER", "AQUILA_ACTION_GLS_TOKEN"],
        )
        .unwrap();

        let contents = fs::read_to_string(&path).unwrap();
        assert_eq!(contents, "HOSTNAME=localhost\n");

        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn read_all_skips_comments_and_blank_lines() {
        let path =
            std::env::temp_dir().join(format!("hydra-env-file-test-{}-e.env", std::process::id()));
        fs::write(
            &path,
            "# a comment\n\nHOSTNAME=localhost\n  \nIMAGE_TAG=abc\n",
        )
        .unwrap();

        let map = read_all(&path).unwrap();

        assert_eq!(map.len(), 2);
        assert_eq!(map.get("HOSTNAME"), Some(&"localhost".to_string()));
        assert_eq!(map.get("IMAGE_TAG"), Some(&"abc".to_string()));

        fs::remove_file(&path).unwrap();
    }
}
