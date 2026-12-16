---
name: manage-installation
description: Install the codezero CLI and manage a local CodeZero installation — first-time setup, start/stop/status/logs, reconfiguring, upgrading to a newer build, and resetting. Use when getting CodeZero running on a machine, operating or troubleshooting an existing installation, or moving it to another version.
---

# Manage a CodeZero installation

`codezero` runs CodeZero locally as a Docker Compose stack. Four facts shape
every command:

- **State is per-directory.** Everything lives in `./.codezero/` (`.env`,
  `docker-compose.yml`, installed-action fragments, update cache). Run
  `codezero` from the directory that holds the installation — "No CodeZero
  setup found. Run `codezero setup` first." in a directory that should have one
  means you're in the wrong place, not that the installation is gone.
- **Docker first.** Every command starts by checking for `docker`, the Compose
  v2 plugin and a running daemon, and fails with a one-line reason when one is
  missing. Nothing works without Docker, not even `plugin ls`.
- **Nothing is baked in.** The setup bundle (wizard + compose stack) is fetched
  live from reticulum, the action catalog from centaurus. Stack or catalog
  changes never need a new `codezero` release.
- **Wizards are interactive.** `setup`, `configure`, `reset` and `--upgrade`
  prompt in the terminal. Run them where the user can answer — hand them off
  rather than scripting replies. The only promptless path is `setup --dev` in a
  fresh directory, and it targets in-progress dev builds, not real installs.

## 1. Install the CLI

| Method | Command |
|---|---|
| Homebrew (macOS/Linux) | `brew install code0-tech/tap/codezero` |
| Cargo | `cargo install codezero` |
| npm (Node 18+) | `npm install -g @code0-tech/cli` |
| mise | `mise use -g github:code0-tech/hydra` |
| Prebuilt binary | <https://github.com/code0-tech/hydra/releases/latest>, put `codezero` on PATH |

Every method installs the same standalone binary; verify with
`codezero --version`.

## 2. First-time setup

```sh
codezero setup
```

Asks a short series of questions (admin account, runtime profiles, image
registry/version — the exact prompts come from the live bundle), writes
`.codezero/`, pulls every image and starts the stack. The first start
downloads a lot; expect a few minutes. It ends with the URL to open:
`CodeZero is ready. Open: http://<hostname>:<port>`.

- With an existing `.codezero/` it asks before overwriting (default no). To
  change settings prefer `configure`; to start over, `reset`.
- `--dev` (for CodeZero developers): skips every prompt, takes manifest
  defaults and the newest in-progress build.
- `--bundle <dir>`: render from a bundle on disk instead of fetching — e.g. a
  local reticulum checkout's `cli/` folder.
  `CODEZERO_RETICULUM_BRANCH=<branch>` fetches from that reticulum branch
  instead of `main`.

## 3. Operate

| Command | Effect |
|---|---|
| `codezero start` | Pull and bring up the whole stack; also applies pending config changes. |
| `codezero stop` | Shut the stack down, keeping volumes — data and secrets survive. |
| `codezero status` | `docker compose ps` for the stack. |
| `codezero logs [service] [--tail N] [-f]` | Logs for one service, or every service. |

For a quick look use `codezero logs <service> --tail 100`; `-f` streams until
interrupted, so avoid it from an agent unless you can kill the process.

Any command may first print a one-line "newer build available" reminder — a
detached, once-a-day check that never blocks. Ignore it unless asked to
upgrade.

## 4. Reconfigure

```sh
codezero configure
```

Re-runs the wizard against the existing install, pre-filled with current
values; pressing Enter on a password keeps the current one. Secrets stay as
they are, installed actions are re-applied, and only services whose
configuration changed get recreated. Needs an existing setup.

## 5. Upgrade (experimental)

```sh
codezero --upgrade --dev            # newest in-progress build
codezero --upgrade --tag <version>  # pin a specific version
```

One of `--tag`/`--dev` is required — there's no stable channel to default to.
It prints current → target for the core platform and the actions, warns that a
refreshed bundle may bring breaking changes, and asks for an explicit yes
(default no). Secrets, the admin account and installed actions are kept.
`--registry`, `--edition` and `--bundle` fine-tune the source the same way
`setup` does. A dedicated `upgrade` command will replace the flag eventually.

## 6. Reset (destructive)

```sh
codezero reset
```

Stops the stack **and deletes its volumes**, removes `.codezero/`, then runs
the interactive setup from scratch — fresh secrets, fresh passwords, data
gone. Never run it on your own judgment as an agent: get the user's explicit
confirmation, and check whether `configure` would do instead.

## Troubleshooting

- Docker errors up front name exactly what's missing: install Docker, update
  it for the Compose v2 plugin, or start the daemon.
- `codezero status`, then `codezero logs <service> --tail 100` for any service
  that isn't running.
- "No CodeZero setup found" usually means the wrong working directory.
- For action problems, see the `manage-actions` skill.
