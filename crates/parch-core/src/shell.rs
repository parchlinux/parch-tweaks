use std::path::PathBuf;

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShellKind {
    OhMyZsh,
    Zinit,
}

#[derive(Debug, Clone)]
pub struct ShellConfig {
    pub name: &'static str,
    pub description: &'static str,
    pub kind: ShellKind,
}

pub const SHELL_CONFIGS: &[ShellConfig] = &[
    ShellConfig {
        name: "Zsh + Oh My Zsh",
        description: "Oh My Zsh with the Powerlevel10k theme",
        kind: ShellKind::OhMyZsh,
    },
    ShellConfig {
        name: "Zsh + Zinit",
        description: "Zinit with autosuggestions and syntax highlighting",
        kind: ShellKind::Zinit,
    },
];

pub const OH_MY_ZSH_REPO: &str = "https://github.com/ohmyzsh/ohmyzsh.git";
pub const POWERLEVEL10K_REPO: &str = "https://github.com/romkatv/powerlevel10k.git";
pub const ZINIT_REPO: &str = "https://github.com/zdharma-continuum/zinit.git";

pub fn get_current_shell() -> Option<String> {
    std::env::var("SHELL").ok()
}

pub fn zsh_path() -> Option<PathBuf> {
    crate::packages::binary_path("zsh")
}

pub fn zshrc() -> PathBuf {
    home().join(".zshrc")
}

pub fn oh_my_zsh_dir() -> PathBuf {
    home().join(".oh-my-zsh")
}

pub fn powerlevel10k_dir() -> PathBuf {
    oh_my_zsh_dir().join("custom/themes/powerlevel10k")
}

pub fn zinit_parent() -> PathBuf {
    home().join(".local/share/zinit")
}

pub fn zinit_dir() -> PathBuf {
    zinit_parent().join("zinit.git")
}

pub fn current_user() -> Option<String> {
    let user = std::env::var("USER")
        .ok()
        .or_else(|| crate::run_command("id", &["-un"]).ok())?;
    if user.is_empty() || user.starts_with('-') {
        return None;
    }
    Some(user)
}

pub fn zshrc_content(kind: ShellKind) -> &'static str {
    match kind {
        ShellKind::OhMyZsh => {
            "export ZSH=\"$HOME/.oh-my-zsh\"\n\
             ZSH_THEME=\"powerlevel10k/powerlevel10k\"\n\
             plugins=(git)\n\
             source $ZSH/oh-my-zsh.sh\n\
             [[ -f \"$HOME/.p10k.zsh\" ]] && source \"$HOME/.p10k.zsh\"\n"
        }
        ShellKind::Zinit => {
            "ZINIT_HOME=\"$HOME/.local/share/zinit/zinit.git\"\n\
             if [[ ! -d \"$ZINIT_HOME\" ]]; then\n\
             \tmkdir -p \"${ZINIT_HOME:h}\"\n\
             \tgit clone --depth=1 https://github.com/zdharma-continuum/zinit.git \"$ZINIT_HOME\"\n\
             fi\n\
             source \"$ZINIT_HOME/zinit.zsh\"\n\
             autoload -Uz _zinit\n\
             (( ${+_comps} )) && _comps[zinit]=_zinit\n\
             zinit light zsh-users/zsh-autosuggestions\n\
             zinit light zsh-users/zsh-syntax-highlighting\n"
        }
    }
}
