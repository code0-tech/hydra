# Skills

Step-by-step instructions for operating a CodeZero installation with the
`codezero` CLI, written for coding agents and humans alike. Each skill lives
in its own folder with a `SKILL.md` (frontmatter `name` + `description`, then
the instructions).

Unlike the action-authoring skills in
[centaurus](https://github.com/code0-tech/centaurus/tree/main/.skills), these
don't assume a checkout of this repo. Everything acts on the directory a
CodeZero installation lives in (the one with `.codezero/`), so an agent can
use them from any project. To give them to an agent, copy the skill folders
into wherever it discovers skills — for Claude Code, `.claude/skills/` in a
project or `~/.claude/skills/` globally.

| Skill | Use it to |
|---|---|
| [`manage-installation`](manage-installation/SKILL.md) | Install the CLI, run first-time setup, start/stop/inspect the stack, reconfigure, upgrade, reset. |
| [`manage-actions`](manage-actions/SKILL.md) | List, install and uninstall actions ("plugins"), and register a locally-developed action. |

For writing an action itself, use centaurus's skills (`create-action`,
`add-function`, ...) — `manage-actions` here only wires a built or in-progress
action into a running installation.
