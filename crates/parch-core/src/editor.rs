use anyhow::Result;
use std::path::PathBuf;

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

#[derive(Debug, Clone)]
pub struct EditorConfig {
    pub name: &'static str,
    pub binary: &'static str,
}

pub const EDITORS: &[EditorConfig] = &[
    EditorConfig {
        name: "Neovim",
        binary: "nvim",
    },
    EditorConfig {
        name: "Emacs",
        binary: "emacs",
    },
    EditorConfig {
        name: "Vim",
        binary: "vim",
    },
];

#[derive(Debug, Clone)]
pub struct NeovimConfig {
    pub name: &'static str,
    pub repo: &'static str,
    pub note: &'static str,
}

pub const NEOVIM_CONFIGS: &[NeovimConfig] = &[
    NeovimConfig {
        name: "NvChad",
        repo: "https://github.com/NvChad/NvChad",
        note: "First launch installs plugins with lazy.nvim.",
    },
    NeovimConfig {
        name: "NvPak",
        repo: "https://github.com/Pakrohk-DotFiles/NvPak.git",
        note: "",
    },
    NeovimConfig {
        name: "LazyVim",
        repo: "https://github.com/LazyVim/starter",
        note: "Remove .git after cloning if you plan to track your own changes.",
    },
];

#[derive(Debug, Clone)]
pub struct EmacsConfig {
    pub name: &'static str,
    pub repo: &'static str,
    pub note: &'static str,
}

pub const EMACS_CONFIGS: &[EmacsConfig] = &[
    EmacsConfig {
        name: "Doom Emacs",
        repo: "https://github.com/doomemacs/doomemacs",
        note: "Run ~/.config/emacs/bin/doom install after cloning.",
    },
    EmacsConfig {
        name: "Spacemacs",
        repo: "https://github.com/syl20bnr/spacemacs",
        note: "Packages install on first launch.",
    },
];

pub fn check_deps(programs: &[&str]) -> Result<()> {
    let missing: Vec<&str> = programs
        .iter()
        .copied()
        .filter(|program| !crate::packages::binary_exists(program))
        .collect();

    if missing.is_empty() {
        Ok(())
    } else {
        Err(anyhow::anyhow!(
            "Missing required programs: {}",
            missing.join(", ")
        ))
    }
}

pub fn get_installed_editor() -> Option<String> {
    EDITORS
        .iter()
        .find(|editor| crate::packages::binary_exists(editor.binary))
        .map(|editor| editor.name.to_string())
}

pub fn neovim_target() -> PathBuf {
    home().join(".config/nvim")
}

pub fn emacs_target(name: &str) -> PathBuf {
    if name == "Spacemacs" {
        home().join(".emacs.d")
    } else {
        home().join(".config/emacs")
    }
}

pub fn save_installed_config(editor: &str, config: &str) -> Result<()> {
    crate::state::set_editor_config(editor, config)
}

pub fn get_installed_config(editor: &str) -> Option<String> {
    crate::state::editor_config(editor)
}
