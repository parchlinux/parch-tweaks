# Changelog

## [0.2.0] - 2026-12-11

### Added
- AI Agents page: install `parch-mcp`, enable or disable `parch-ops-server` for Codex, Claude Code, Antigravity, and OpenCode, and copy sample configs.
- Sample MCP configs under `/usr/share/parch-tweaks/mcp/`.
- Per-editor and shell setup backups with rollback on failure.
- Log window cancel button, command timeout, and rollback steps.
- Single `pacman -Qq` package cache instead of one query per package.
- State file at `$XDG_STATE_HOME/parch-tweaks/state.json`.

### Changed
- Relicensed to AGPL-3.0-or-later.
- Package installs use `pacman -S --needed` instead of `pacman -Sy`.
- AUR helper page installs helpers and keeps existing ones instead of removing the current helper.
- Shell page supports Zsh with Oh My Zsh or Zinit, backs up `.zshrc`, and sets the login shell.
- Editor state is tracked per editor; Neovim is detected through `nvim`.
- System version falls back to `BUILD_ID` on Parch.
- Removed the unused Tokio runtime and async installers.
- Editor config cloning no longer deletes an existing config without a backup.

### Fixed
- Packaging: removed the removed `ptt` binary, dropped the tag-based `pkgver`, added runtime dependencies, installed the license.
- Emoji, editor, and shell changes no longer leave the system without a working setup on failure.
- Radio buttons are grouped so only one option is active.
- Editor check marks update when switching configurations.
- Removed the unavailable `fluent-emojies` option and the deprecated LunarVim entry.
- Removed Fish + Fisher until it can be implemented without a broken shell pipeline.

## [0.1.1] - 2026-07-08

### Added
- Real-time log window (`gui/src/log_window.rs`) for all install operations, streaming stdout/stderr line-by-line via `Command::spawn` + `BufReader`.
- Dependency checking (`editor::check_deps`) before editor config installs.
- Persistence of installed editor config state via `~/.config/parch-tweaks/installed_config.txt`.

### Changed
- Bumped all crate versions from `0.1.0` to `0.1.1`.
- Editor config installs (`install_neovim_config`, `install_emacs_config`) are now synchronous — removed `async`, removed `run_pkexec`/`pacman` calls, use plain `git clone` to user config directories.
- All page install buttons (emoji, AUR, fonts, shell, editors) now open a `LogWindow` instead of using `glib::spawn_future_local`.
- Emoji and AUR pages now remove the old package before installing the new one (two `pkexec` commands instead of one).
- Shell page installs `zsh` via pkexec before running the shell config command.
- Editor config rows show a check mark icon after successful install, and restore the check mark on next launch.
### Fixed
- **Tokio runtime panic**: `gui/src/main.rs` now creates a `tokio::runtime::Runtime` and calls `.enter()`, so `tokio::task::spawn_blocking` calls in `parch-core` no longer panic.
- **System info GTK thread issue**: `gui/src/pages/system_info.rs` replaced `glib::spawn_future_local` + `tokio::task::spawn_blocking` with plain `std::thread::spawn` for launching system binaries.
- **AdwNavigationPage missing-title warnings**: Added `.title("")` to sidebar and content `NavigationPage` builders in `gui/src/app.rs`.

### Removed
- CLI/TUI binary (`ptt`) — removed `"cli"` from workspace members in root `Cargo.toml`.

### Notes
- The `__CLOSE__` / `__SUCCESS__` signal messages are still present in `log_window.rs` but `__CLOSE__` is never sent (window stays open until user dismisses it).
- The `cli/` directory and its `Cargo.toml` still exist on disk but are no longer built by the workspace.
