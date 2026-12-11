use serde_json::{json, Value};

use super::agents::AgentId;
use super::config::{insert_codex_into, SERVER_KEY};

fn program() -> String {
    super::server_command()
        .program
        .to_string_lossy()
        .into_owned()
}

fn pretty(value: Value) -> String {
    let mut text = serde_json::to_string_pretty(&value).expect("serialisable value");
    text.push('\n');
    text
}

pub fn snippet(id: AgentId) -> String {
    let program = program();
    match id {
        AgentId::Codex => insert_codex_into("", &program).expect("valid TOML"),
        AgentId::ClaudeCode => pretty(json!({
            "mcpServers": {
                SERVER_KEY: {
                    "type": "stdio",
                    "command": program,
                    "args": []
                }
            }
        })),
        AgentId::Antigravity | AgentId::AntigravityCli => pretty(json!({
            "mcpServers": {
                SERVER_KEY: {
                    "command": program,
                    "args": []
                }
            }
        })),
        AgentId::OpenCode => pretty(json!({
            "mcp": {
                SERVER_KEY: {
                    "type": "local",
                    "command": [program],
                    "enabled": true
                }
            }
        })),
    }
}

pub fn generic_snippet() -> String {
    pretty(json!({
        "mcpServers": {
            SERVER_KEY: {
                "command": program(),
                "args": []
            }
        }
    }))
}
