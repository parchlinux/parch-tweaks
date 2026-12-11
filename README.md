# Parch Linux Tweaks

GUI configuration tool for Parch Linux. Manage emoji sets, AUR helpers, editor
configurations, fonts, shell setups, and the Parch MCP server for AI coding
agents.

## Install

```bash
sudo pacman -S parch-tweaks
```

## Usage

```bash
parch-tweaks
```

The AI Agents page can install `parch-mcp` (once it is in the repositories),
enable it for Codex, Claude Code, Antigravity, and OpenCode, and show the exact
configuration for each one. Sample files are installed to
`/usr/share/parch-tweaks/mcp/`.

## Building

```bash
cargo build --release
```

## Packaging

```bash
makepkg -si
```

## License

AGPL-3.0-or-later. See `LICENSE`.
