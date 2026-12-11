use crate::packages;
use anyhow::{Context, Result};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item, Value as TomlValue};

use super::config::SERVER_KEY;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentId {
    Codex,
    ClaudeCode,
    Antigravity,
    AntigravityCli,
    OpenCode,
}

impl AgentId {
    pub const ALL: &'static [AgentId] = &[
        AgentId::Codex,
        AgentId::ClaudeCode,
        AgentId::Antigravity,
        AgentId::AntigravityCli,
        AgentId::OpenCode,
    ];

    pub fn all() -> &'static [AgentId] {
        Self::ALL
    }

    pub fn name(self) -> &'static str {
        match self {
            AgentId::Codex => "Codex",
            AgentId::ClaudeCode => "Claude Code",
            AgentId::Antigravity => "Antigravity IDE",
            AgentId::AntigravityCli => "Antigravity CLI",
            AgentId::OpenCode => "OpenCode",
        }
    }

    pub(crate) fn id_str(self) -> &'static str {
        match self {
            AgentId::Codex => "codex",
            AgentId::ClaudeCode => "claude-code",
            AgentId::Antigravity => "antigravity",
            AgentId::AntigravityCli => "antigravity-cli",
            AgentId::OpenCode => "opencode",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentStatus {
    NotDetected,
    NotConfigured,
    Configured,
    ConfiguredDifferently,
    Malformed,
}

#[derive(Debug, Clone)]
pub struct AgentInfo {
    pub id: AgentId,
    pub name: &'static str,
    pub detected: bool,
    pub config_path: PathBuf,
    pub status: AgentStatus,
    pub detail: String,
}

pub(crate) fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

pub(crate) fn codex_config() -> PathBuf {
    home().join(".codex/config.toml")
}

pub(crate) fn claude_config() -> PathBuf {
    home().join(".claude.json")
}

pub(crate) fn antigravity_config() -> PathBuf {
    home().join(".gemini/antigravity/mcp_config.json")
}

pub(crate) fn antigravity_cli_config() -> PathBuf {
    home().join(".gemini/config/mcp_config.json")
}

pub(crate) fn opencode_config() -> PathBuf {
    let base = home().join(".config/opencode");
    let json = base.join("opencode.json");
    if json.exists() {
        return json;
    }
    let jsonc = base.join("opencode.jsonc");
    if jsonc.exists() {
        return jsonc;
    }
    json
}

pub(crate) fn config_path(id: AgentId) -> PathBuf {
    match id {
        AgentId::Codex => codex_config(),
        AgentId::ClaudeCode => claude_config(),
        AgentId::Antigravity => antigravity_config(),
        AgentId::AntigravityCli => antigravity_cli_config(),
        AgentId::OpenCode => opencode_config(),
    }
}

pub(crate) fn detected(id: AgentId) -> bool {
    let path = config_path(id);
    match id {
        AgentId::Codex => packages::binary_path("codex").is_some() || path.exists(),
        AgentId::ClaudeCode => packages::binary_path("claude").is_some() || path.exists(),
        AgentId::OpenCode => packages::binary_path("opencode").is_some() || path.exists(),
        AgentId::Antigravity | AgentId::AntigravityCli => path.exists(),
    }
}

pub(crate) fn read_entry(id: AgentId, text: &str) -> Result<Option<Value>> {
    match id {
        AgentId::Codex => read_codex_entry(text),
        AgentId::ClaudeCode => read_mcp_servers_entry(text),
        AgentId::Antigravity | AgentId::AntigravityCli => read_mcp_servers_entry(text),
        AgentId::OpenCode => read_opencode_entry(text),
    }
}

fn read_codex_entry(text: &str) -> Result<Option<Value>> {
    let doc = text
        .parse::<DocumentMut>()
        .context("invalid Codex config.toml")?;
    Ok(doc
        .as_table()
        .get("mcp_servers")
        .and_then(Item::as_table)
        .and_then(|table| table.get(SERVER_KEY))
        .map(toml_item_to_json))
}

fn read_mcp_servers_entry(text: &str) -> Result<Option<Value>> {
    let root: Value = serde_json::from_str(text).context("invalid JSON config")?;
    Ok(root
        .get("mcpServers")
        .and_then(|servers| servers.get(SERVER_KEY))
        .cloned())
}

fn read_opencode_entry(text: &str) -> Result<Option<Value>> {
    let root: Value = serde_json::from_str(text).context("invalid JSON config")?;
    let Some(mcp) = root.get("mcp") else {
        return Ok(None);
    };
    if let Some(entry) = mcp.get(SERVER_KEY) {
        return Ok(Some(entry.clone()));
    }
    Ok(mcp
        .get("servers")
        .and_then(|servers| servers.get(SERVER_KEY))
        .cloned())
}

pub(crate) fn matches_expected(id: AgentId, entry: &Value, program: &str) -> bool {
    match id {
        AgentId::OpenCode => entry
            .get("command")
            .and_then(Value::as_array)
            .map(|command| command.len() == 1 && command[0].as_str() == Some(program))
            .unwrap_or(false),
        _ => {
            let command_ok = entry.get("command").and_then(Value::as_str) == Some(program);
            let args_ok = match entry.get("args") {
                Some(args) => args.as_array().map(Vec::is_empty).unwrap_or(false),
                None => true,
            };
            command_ok && args_ok
        }
    }
}

fn toml_item_to_json(item: &Item) -> Value {
    match item {
        Item::Value(value) => toml_value_to_json(value),
        Item::Table(table) => {
            let mut map = Map::new();
            for (key, item) in table.iter() {
                map.insert(key.to_string(), toml_item_to_json(item));
            }
            Value::Object(map)
        }
        Item::ArrayOfTables(tables) => Value::Array(
            tables
                .iter()
                .map(|table| toml_item_to_json(&Item::Table(table.clone())))
                .collect(),
        ),
        Item::None => Value::Null,
    }
}

fn toml_value_to_json(value: &TomlValue) -> Value {
    match value {
        TomlValue::String(value) => Value::String(value.value().clone()),
        TomlValue::Integer(value) => Value::from(*value.value()),
        TomlValue::Float(value) => Value::from(*value.value()),
        TomlValue::Boolean(value) => Value::from(*value.value()),
        TomlValue::Datetime(value) => Value::String(value.value().to_string()),
        TomlValue::Array(array) => Value::Array(array.iter().map(toml_value_to_json).collect()),
        TomlValue::InlineTable(table) => {
            let mut map = Map::new();
            for (key, value) in table.iter() {
                map.insert(key.to_string(), toml_value_to_json(value));
            }
            Value::Object(map)
        }
    }
}

pub(crate) fn status(id: AgentId, path: &Path) -> (AgentStatus, String) {
    if !detected(id) {
        return (AgentStatus::NotDetected, "agent not detected".to_string());
    }
    let text = match read_optional(path) {
        Ok(Some(text)) => text,
        Ok(None) => return (AgentStatus::NotConfigured, "no config file yet".to_string()),
        Err(error) => return (AgentStatus::Malformed, error.to_string()),
    };
    match read_entry(id, &text) {
        Ok(None) => (AgentStatus::NotConfigured, "not configured".to_string()),
        Ok(Some(entry)) => {
            let program = super::server_command().program;
            if matches_expected(id, &entry, &program.to_string_lossy()) {
                (
                    AgentStatus::Configured,
                    "parch-linux registered".to_string(),
                )
            } else {
                (
                    AgentStatus::ConfiguredDifferently,
                    "parch-linux entry has a different command".to_string(),
                )
            }
        }
        Err(error) => (
            AgentStatus::Malformed,
            format!("config parse error: {error}"),
        ),
    }
}

pub(crate) fn read_optional(path: &Path) -> Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error).with_context(|| format!("failed to read {}", path.display())),
    }
}
