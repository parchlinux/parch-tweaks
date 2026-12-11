# Parch MCP sample configurations

These files show the entry for `parch-ops-server` (package `parch-mcp`). The AI
Agents page in parch-tweaks can write them for you. If you edit by hand, restart
the agent after saving.

## Codex

Path: `~/.codex/config.toml`

```sh
codex mcp add parch-linux -- /usr/bin/parch-ops-server
codex mcp list
codex mcp remove parch-linux
```

See `codex.toml`.

## Claude Code

User scope: `~/.claude.json`

```sh
claude mcp add -s user -t stdio parch-linux -- /usr/bin/parch-ops-server
claude mcp list
claude mcp remove parch-linux -s user
```

See `claude-code.json`.

## Antigravity

IDE path: `~/.gemini/antigravity/mcp_config.json`

The Antigravity CLI uses `~/.gemini/config/mcp_config.json`. Close the editor
before editing its config so the app does not overwrite the change.

See `antigravity.json`.

## OpenCode

Global path: `~/.config/opencode/opencode.json`

```sh
opencode mcp add --global parch-linux -- /usr/bin/parch-ops-server
opencode mcp list
```

OpenCode has no `mcp remove` subcommand. Remove the `parch-linux` entry from the
config by hand, or disable it with `"disabled": true` on newer versions.

See `opencode.json`.

## Scope

The server exposes read-only diagnostics: distro and package information,
pacman history, system health, Parch wiki and forum search, and AUR metadata and
PKGBUILD auditing. It does not install or remove packages for the agent.
