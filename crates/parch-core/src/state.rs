use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct State {
    #[serde(default)]
    pub editor_configs: BTreeMap<String, String>,
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub fn state_dir() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home().join(".local/state"))
        .join("parch-tweaks")
}

pub fn state_path() -> PathBuf {
    state_dir().join("state.json")
}

pub fn backups_dir() -> PathBuf {
    state_dir().join("backups")
}

pub fn load() -> State {
    std::fs::read_to_string(state_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

pub fn save(state: &State) -> Result<()> {
    std::fs::create_dir_all(state_dir())?;
    let tmp = state_path().with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(state)?)?;
    std::fs::rename(tmp, state_path())?;
    Ok(())
}

pub fn set_editor_config(editor: &str, config: &str) -> Result<()> {
    let mut state = load();
    state
        .editor_configs
        .insert(editor.to_string(), config.to_string());
    save(&state)
}

pub fn editor_config(editor: &str) -> Option<String> {
    load().editor_configs.get(editor).cloned()
}

pub fn backup_path(name: &str) -> PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    backups_dir().join(format!("{name}-{stamp}"))
}
