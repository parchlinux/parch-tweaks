mod agents;
mod config;
mod snippets;
mod state;

pub use agents::{AgentId, AgentInfo, AgentStatus};
pub use snippets::{generic_snippet, snippet};

use anyhow::{anyhow, bail, Context, Result};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use config::SERVER_KEY;

pub struct ServerCommand {
    pub program: PathBuf,
    pub args: Vec<String>,
}

pub fn server_command() -> ServerCommand {
    let program = crate::packages::binary_path("parch-ops-server")
        .unwrap_or_else(|| PathBuf::from("/usr/bin/parch-ops-server"));
    ServerCommand {
        program,
        args: Vec::new(),
    }
}

pub fn server_installed() -> bool {
    crate::packages::is_installed("parch-mcp")
        || crate::packages::binary_path("parch-ops-server").is_some()
}

pub fn server_version() -> Option<String> {
    crate::run_command("pacman", &["-Q", "parch-mcp"])
        .ok()
        .and_then(|output| output.split_whitespace().nth(1).map(ToString::to_string))
}

pub fn managed(id: AgentId) -> bool {
    state::get(id.id_str()).is_some()
}

pub fn agents() -> Vec<AgentInfo> {
    AgentId::all()
        .iter()
        .map(|&id| {
            let config_path = agents::config_path(id);
            let detected = agents::detected(id);
            let (status, detail) = agents::status(id, &config_path);
            AgentInfo {
                id,
                name: id.name(),
                detected,
                config_path,
                status,
                detail,
            }
        })
        .collect()
}

pub fn apply(id: AgentId) -> Result<()> {
    let program = server_command().program.to_string_lossy().into_owned();
    match id {
        AgentId::Codex => apply_codex(&program),
        AgentId::ClaudeCode => apply_claude(&program),
        AgentId::Antigravity => apply_json_servers(id, &program),
        AgentId::AntigravityCli => apply_json_servers(id, &program),
        AgentId::OpenCode => apply_opencode(&program),
    }
}

pub fn remove(id: AgentId) -> Result<()> {
    match id {
        AgentId::Codex => remove_codex(),
        AgentId::ClaudeCode => remove_claude(),
        AgentId::Antigravity | AgentId::AntigravityCli => remove_json_servers(id),
        AgentId::OpenCode => remove_opencode(),
    }
}

fn apply_codex(program: &str) -> Result<()> {
    let id = AgentId::Codex;
    let config = agents::codex_config();
    let text = agents::read_optional(&config)?;
    let existing = match &text {
        Some(text) => agents::read_entry(id, text)?,
        None => None,
    };
    if let Some(entry) = &existing {
        if agents::matches_expected(id, entry, program) {
            return record(id, &config, entry.clone());
        }
        bail!(conflict(id));
    }

    if crate::packages::binary_path("codex").is_some() {
        backup(&config)?;
        run_cli("codex", &["mcp", "add", SERVER_KEY, "--", program])?;
        let entry = current_entry(id, &config)?.unwrap_or_else(|| config::server_entry(program));
        record(id, &config, entry)
    } else {
        let updated = config::insert_codex_into(text.as_deref().unwrap_or(""), program)?;
        backup(&config)?;
        write_atomic(&config, &updated)?;
        record(id, &config, config::server_entry(program))
    }
}

fn apply_claude(program: &str) -> Result<()> {
    if crate::packages::binary_path("claude").is_none() {
        bail!("claude CLI not found on PATH");
    }
    let id = AgentId::ClaudeCode;
    let config = agents::claude_config();
    let text = agents::read_optional(&config)?;
    let existing = match &text {
        Some(text) => agents::read_entry(id, text)?,
        None => None,
    };
    if let Some(entry) = &existing {
        if agents::matches_expected(id, entry, program) {
            return record(id, &config, entry.clone());
        }
        bail!(conflict(id));
    }

    backup(&config)?;
    run_cli(
        "claude",
        &[
            "mcp", "add", "-s", "user", "-t", "stdio", SERVER_KEY, "--", program,
        ],
    )?;
    let entry = current_entry(id, &config)?.unwrap_or_else(|| config::server_entry(program));
    record(id, &config, entry)
}

fn apply_json_servers(id: AgentId, program: &str) -> Result<()> {
    let config = agents::config_path(id);
    let text = agents::read_optional(&config)?;
    let existing = match &text {
        Some(text) => agents::read_entry(id, text)?,
        None => None,
    };
    if let Some(entry) = &existing {
        if agents::matches_expected(id, entry, program) {
            return record(id, &config, entry.clone());
        }
        bail!(conflict(id));
    }

    let updated = config::insert_mcp_servers_into(text.as_deref().unwrap_or(""), program)?;
    backup(&config)?;
    write_atomic(&config, &updated)?;
    record(id, &config, config::server_entry(program))
}

fn apply_opencode(program: &str) -> Result<()> {
    let id = AgentId::OpenCode;
    let config = agents::opencode_config();
    let text = agents::read_optional(&config)?;
    let existing = match &text {
        Some(text) => agents::read_entry(id, text)?,
        None => None,
    };
    if let Some(entry) = &existing {
        if agents::matches_expected(id, entry, program) {
            return record(id, &config, entry.clone());
        }
        bail!(conflict(id));
    }

    if crate::packages::binary_path("opencode").is_some() {
        backup(&config)?;
        run_cli(
            "opencode",
            &["mcp", "add", "--global", SERVER_KEY, "--", program],
        )?;
        let entry = current_entry(id, &config)?.unwrap_or_else(
            || serde_json::json!({ "type": "local", "command": [program], "enabled": true }),
        );
        record(id, &config, entry)
    } else {
        let updated = config::insert_opencode_into(text.as_deref().unwrap_or(""), program)?;
        backup(&config)?;
        write_atomic(&config, &updated)?;
        let entry = current_entry(id, &config)?.unwrap_or_else(
            || serde_json::json!({ "type": "local", "command": [program], "enabled": true }),
        );
        record(id, &config, entry)
    }
}

fn remove_codex() -> Result<()> {
    let id = AgentId::Codex;
    let Some(record) = state::get(id.id_str()) else {
        return Ok(());
    };
    let config = agents::codex_config();
    let Some(text) = agents::read_optional(&config)? else {
        return state::clear(id.id_str());
    };
    let Some(entry) = agents::read_entry(id, &text)? else {
        return state::clear(id.id_str());
    };
    ensure_unmodified(id, &record.entry, &entry)?;

    backup(&config)?;
    if crate::packages::binary_path("codex").is_some() {
        run_cli("codex", &["mcp", "remove", SERVER_KEY])?;
    } else {
        let updated = config::remove_codex_from(&text)?;
        write_atomic(&config, &updated)?;
    }
    state::clear(id.id_str())
}

fn remove_claude() -> Result<()> {
    let id = AgentId::ClaudeCode;
    let Some(record) = state::get(id.id_str()) else {
        return Ok(());
    };
    let config = agents::claude_config();
    let Some(text) = agents::read_optional(&config)? else {
        return state::clear(id.id_str());
    };
    let Some(entry) = agents::read_entry(id, &text)? else {
        return state::clear(id.id_str());
    };
    ensure_unmodified(id, &record.entry, &entry)?;

    if crate::packages::binary_path("claude").is_none() {
        bail!("claude CLI not found on PATH; cannot remove the entry");
    }
    backup(&config)?;
    run_cli("claude", &["mcp", "remove", SERVER_KEY, "-s", "user"])?;
    state::clear(id.id_str())
}

fn remove_json_servers(id: AgentId) -> Result<()> {
    let Some(record) = state::get(id.id_str()) else {
        return Ok(());
    };
    let config = agents::config_path(id);
    let Some(text) = agents::read_optional(&config)? else {
        return state::clear(id.id_str());
    };
    let Some(entry) = agents::read_entry(id, &text)? else {
        return state::clear(id.id_str());
    };
    ensure_unmodified(id, &record.entry, &entry)?;

    let updated = config::remove_mcp_servers_from(&text)?;
    backup(&config)?;
    write_atomic(&config, &updated)?;
    state::clear(id.id_str())
}

fn remove_opencode() -> Result<()> {
    let id = AgentId::OpenCode;
    let Some(record) = state::get(id.id_str()) else {
        return Ok(());
    };
    let config = agents::opencode_config();
    let Some(text) = agents::read_optional(&config)? else {
        return state::clear(id.id_str());
    };
    let Some(entry) = agents::read_entry(id, &text)? else {
        return state::clear(id.id_str());
    };
    ensure_unmodified(id, &record.entry, &entry)?;

    let updated = config::remove_opencode_from(&text)?;
    backup(&config)?;
    write_atomic(&config, &updated)?;
    state::clear(id.id_str())
}

fn ensure_unmodified(id: AgentId, stored: &Value, current: &Value) -> Result<()> {
    if stored != current {
        bail!(
            "{} entry was modified outside parch-tweaks; refusing to remove it",
            id.name()
        );
    }
    Ok(())
}

fn conflict(id: AgentId) -> anyhow::Error {
    anyhow!(
        "{} already has a different {} entry; remove it first",
        id.name(),
        SERVER_KEY
    )
}

fn record(id: AgentId, config: &Path, entry: Value) -> Result<()> {
    state::set(id.id_str(), config.to_string_lossy().into_owned(), entry)
}

fn current_entry(id: AgentId, config: &Path) -> Result<Option<Value>> {
    match agents::read_optional(config)? {
        Some(text) => agents::read_entry(id, &text),
        None => Ok(None),
    }
}

fn run_cli(program: &str, args: &[&str]) -> Result<String> {
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("failed to run {program}"))?;

    let start = Instant::now();
    loop {
        if child.try_wait()?.is_some() {
            let output = child
                .wait_with_output()
                .with_context(|| format!("failed to collect {program} output"))?;
            if output.status.success() {
                return Ok(String::from_utf8_lossy(&output.stdout).trim().to_string());
            }
            let stderr = String::from_utf8_lossy(&output.stderr);
            bail!("{} {} failed: {}", program, args.join(" "), stderr.trim());
        }
        if start.elapsed() >= Duration::from_secs(15) {
            let _ = child.kill();
            let _ = child.wait();
            bail!("{} {} timed out after 15s", program, args.join(" "));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn backup(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }
    let dir = crate::state::backups_dir().join("mcp");
    std::fs::create_dir_all(&dir).with_context(|| format!("failed to create {}", dir.display()))?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config");
    let destination = dir.join(format!("{name}-{}", unique_suffix()));
    std::fs::copy(path, &destination)
        .with_context(|| format!("failed to back up {}", path.display()))?;
    Ok(())
}

pub(crate) fn write_atomic(path: &Path, contents: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    let permissions = std::fs::metadata(path).ok().map(|meta| meta.permissions());
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config");
    let tmp = path.with_file_name(format!(".{name}.tmp-{}", unique_suffix()));

    std::fs::write(&tmp, contents).with_context(|| format!("failed to write {}", tmp.display()))?;
    if let Some(permissions) = permissions {
        std::fs::set_permissions(&tmp, permissions)
            .with_context(|| format!("failed to set permissions on {}", tmp.display()))?;
    }
    if let Err(error) = std::fs::rename(&tmp, path) {
        let _ = std::fs::remove_file(&tmp);
        return Err(error).with_context(|| format!("failed to replace {}", path.display()));
    }
    Ok(())
}

fn unique_suffix() -> String {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format!("{}.{}", now.as_secs(), now.subsec_nanos())
}
