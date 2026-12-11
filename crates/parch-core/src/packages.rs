use std::collections::HashSet;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::OnceLock;

static INSTALLED: OnceLock<HashSet<String>> = OnceLock::new();

pub fn installed() -> &'static HashSet<String> {
    INSTALLED.get_or_init(|| match crate::run_command("pacman", &["-Qq"]) {
        Ok(output) => output
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(ToString::to_string)
            .collect(),
        Err(_) => HashSet::new(),
    })
}

pub fn is_installed(name: &str) -> bool {
    installed().contains(name)
}

pub fn binary_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|candidate| {
            candidate.is_file()
                && candidate
                    .metadata()
                    .map(|meta| meta.permissions().mode() & 0o111 != 0)
                    .unwrap_or(false)
        })
}

pub fn binary_exists(name: &str) -> bool {
    binary_path(name).is_some()
}
