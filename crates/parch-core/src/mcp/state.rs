use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Default, Serialize, Deserialize)]
struct StateFile {
    #[serde(default)]
    agents: BTreeMap<String, Record>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Record {
    pub config_path: String,
    pub timestamp: u64,
    pub entry: Value,
}

fn path() -> PathBuf {
    crate::state::state_dir().join("mcp.json")
}

fn load() -> StateFile {
    std::fs::read_to_string(path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn save(state: &StateFile) -> Result<()> {
    let mut text = serde_json::to_string_pretty(state)?;
    text.push('\n');
    super::write_atomic(&path(), &text)
}

pub(crate) fn get(id: &str) -> Option<Record> {
    load().agents.get(id).cloned()
}

pub(crate) fn set(id: &str, config_path: String, entry: Value) -> Result<()> {
    let mut state = load();
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    state.agents.insert(
        id.to_string(),
        Record {
            config_path,
            timestamp,
            entry,
        },
    );
    save(&state).context("failed to write mcp state")
}

pub(crate) fn clear(id: &str) -> Result<()> {
    let mut state = load();
    if state.agents.remove(id).is_some() {
        save(&state)?;
    }
    Ok(())
}
