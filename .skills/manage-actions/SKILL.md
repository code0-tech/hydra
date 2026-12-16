---
name: manage-actions
description: List, install and uninstall CodeZero actions ("plugins"), pin their versions, and register a locally-developed action with the runtime. Use when adding an integration to a CodeZero installation, removing one, or wiring an action you're developing into the stack.
---

# Manage CodeZero actions

Actions (the CLI calls them plugins) are the integrations a CodeZero flow can
call. Each installed action runs as its own container on top of the base
stack. The catalog of installable actions is fetched live from
[centaurus](https://github.com/code0-tech/centaurus), so it grows without a
CLI update.

Run every command from the installation directory (the one with `.codezero/`),
with Docker running. `plugin ls` works before any setup; `install` and
`register` refuse until `codezero setup` has run.

## See what's available and installed

```sh
codezero plugin ls
```

Prints one table: NAME, STATUS, REQUIRES, DESCRIPTION. STATUS is `installed`
(added via `plugin install`), `registered` (a local identifier added via
`plugin register`) or `-` (available). Check REQUIRES before installing.

## Install

```sh
codezero plugin install gls-action          # version from ACTION_IMAGE_TAG in .env
codezero plugin install gls-action@1.2.3    # pin a version
```

Names match the catalog name, the identifier, or the identifier without
`-action` — `gls` and `gls-action` are the same action. An unknown name fails
and lists every available one.

What it does: writes a compose fragment to `.codezero/actions/<identifier>.yml`,
adds an `AQUILA_ACTION_<KEY>_IDENTIFIER`/`_TOKEN` pair to `.codezero/.env`,
starts the action's container and restarts Aquila to accept it. If that apply
step fails, the output says so — run `codezero start` to finish. Re-installing
an already-installed action is fine; it rotates the token and prints `Updated`.

Failures to expect:

- **No `ACTION_IMAGE_TAG` set** — there's no default version to install. Run
  `codezero configure` to set one, or pin `<name>@<version>`.
- **Missing dependency** — `rest-action` and `cron-action` ship inside the
  base stack behind the `runtime` compose profile: enable that profile via
  `codezero configure`. Anything else: `codezero plugin install <dep>` first.
  The error names the dependency either way.

## Uninstall

```sh
codezero plugin uninstall gls-action
```

Stops and removes the container, deletes the compose fragment and the `.env`
token pair, and restarts Aquila. Uninstalling something that isn't installed
only warns.

## Develop an action locally

To point an in-progress action at the stack without an image build or catalog
entry:

```sh
codezero plugin register my-action     # any identifier you like
```

registers the identifier with Aquila and prints what the locally-running
process needs:

```
AQUILA_URL=localhost:<grpc port>
AUTH_TOKEN=<fresh token>
```

Export those for your `npm run dev`/`cargo run` and the action connects like
an installed one. If you lose the token, `register` the same identifier again
to rotate it (the old one stops working). It shows as `registered` in
`plugin ls`. Remove it with:

```sh
codezero plugin unregister my-action
```

To scaffold or extend the action itself, use centaurus's skills
(`create-action`, `add-function`, ...) — this one only connects it.

## Test against a different catalog

- `CODEZERO_CATALOG_BRANCH=<branch> codezero plugin ls` — fetch the catalog
  from an unmerged centaurus branch instead of `main`.
- `--index <path>` (on `ls`/`install`/`uninstall`) — read the catalog from a
  JSON file on disk (`{"actions": [...]}`) instead of the network.

## Troubleshooting

- "No CodeZero setup found" — wrong working directory, or run `codezero setup`
  first.
- An action's logs: `codezero logs <identifier> --tail 100`.
- Installed but not reachable: `codezero status`; if Aquila didn't restart
  cleanly after an install/uninstall, `codezero start` re-applies everything.
