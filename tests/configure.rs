#![cfg(unix)]

use std::{
    fs::{self, File},
    io::{Read, Write},
    os::{fd::AsFd, unix::fs::symlink},
    process::{Command, Stdio},
    time::{Duration, Instant},
};

use nix::{
    poll::{PollFd, PollFlags, poll},
    pty::openpty,
    sys::termios::{LocalFlags, tcgetattr},
};

#[test]
fn enter_keeps_a_multiline_password_without_confirmation() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let install = root.join(".codezero");
    fs::create_dir(&install)?;
    let saved = "INITIAL_ROOT_PASSWORD='first line\nIMAGE_TAG=part of password'\n";
    fs::write(install.join(".env"), saved)?;
    fs::write(
        root.join(".env"),
        "HOSTNAME=localhost\nINITIAL_ROOT_PASSWORD=default\n",
    )?;
    fs::write(
        root.join("manifest.json"),
        r#"{
            "version": "0.1.0",
            "steps": [{"type":"password","id":"initial_root_password","section":"Admin",
                       "prompt":"Root password","confirm":true}],
            "templates": [{"template":".env","output":".env"}]
        }"#,
    )?;
    // Keep the CLI offline and prevent any access to a real Docker installation.
    fs::write(
        install.join("update-check.json"),
        r#"{"checked_at":18446744073709551615,"latest_tag":""}"#,
    )?;
    symlink("/usr/bin/true", root.join("docker"))?;

    let pty = openpty(None, None)?;
    let mut terminal = File::from(pty.master);
    let mut child = Command::new(env!("CARGO_BIN_EXE_codezero"))
        .args(["configure", "--bundle", "."])
        .current_dir(root)
        .env("PATH", root)
        .env("NO_COLOR", "1")
        .stdin(pty.slave.try_clone()?)
        .stderr(pty.slave.try_clone()?)
        .stdout(Stdio::null())
        .spawn()?;

    let deadline = Instant::now() + Duration::from_secs(10);
    let mut output = Vec::new();
    let mut sent = false;
    while child.try_wait()?.is_none() {
        if Instant::now() >= deadline {
            child.kill()?;
            child.wait()?;
            anyhow::bail!("configure did not finish after one Enter");
        }
        let mut fds = [PollFd::new(terminal.as_fd(), PollFlags::POLLIN)];
        if poll(&mut fds, 10u16)? > 0 {
            let mut buf = [0; 1024];
            let n = terminal.read(&mut buf)?;
            output.extend_from_slice(&buf[..n]);
        }
        // console flushes input when it turns echo off. Wait for the secure read.
        if !sent
            && String::from_utf8_lossy(&output).contains("leave blank to keep current")
            && !tcgetattr(&pty.slave)?
                .local_flags
                .contains(LocalFlags::ECHO)
        {
            terminal.write_all(b"\r")?;
            sent = true;
        }
    }
    assert!(child.wait()?.success());
    assert!(sent);
    let prompts = String::from_utf8(output)?;
    assert!(!prompts.contains("Confirm root password"));
    assert!(!prompts.contains("first line"));
    assert_eq!(
        fs::read_to_string(install.join(".env"))?,
        format!("HOSTNAME=localhost\n{saved}")
    );
    Ok(())
}
