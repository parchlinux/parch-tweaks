use anyhow::{anyhow, Context, Result};
use serde_json::{json, Map, Value};
use toml_edit::{Array, DocumentMut, Item, Table, Value as TomlValue};

pub(crate) const SERVER_KEY: &str = "parch-linux";

pub(crate) fn insert_codex_into(text: &str, program: &str) -> Result<String> {
    let mut doc = text
        .parse::<DocumentMut>()
        .context("invalid Codex config.toml")?;
    let mut server = Table::new();
    server.insert("command", Item::Value(TomlValue::from(program)));
    server.insert("args", Item::Value(TomlValue::Array(Array::new())));

    let root = doc.as_table_mut();
    let servers = root
        .entry("mcp_servers")
        .or_insert(Item::Table(Table::new()))
        .as_table_mut()
        .ok_or_else(|| anyhow!("mcp_servers is not a table"))?;
    servers.insert(SERVER_KEY, Item::Table(server));
    Ok(doc.to_string())
}

pub(crate) fn remove_codex_from(text: &str) -> Result<String> {
    let mut doc = text
        .parse::<DocumentMut>()
        .context("invalid Codex config.toml")?;
    let mut remove_parent = false;
    if let Some(servers) = doc
        .as_table_mut()
        .get_mut("mcp_servers")
        .and_then(Item::as_table_mut)
    {
        if servers.remove(SERVER_KEY).is_some() {
            remove_parent = servers.is_empty();
        }
    }
    if remove_parent {
        doc.as_table_mut().remove("mcp_servers");
    }
    Ok(doc.to_string())
}

pub(crate) fn insert_mcp_servers_into(text: &str, program: &str) -> Result<String> {
    let mut root = parse_object(text)?;
    let map = root.as_object_mut().expect("checked object");
    let servers = map
        .entry("mcpServers")
        .or_insert_with(|| Value::Object(Map::new()));
    let servers = servers
        .as_object_mut()
        .ok_or_else(|| anyhow!("mcpServers is not an object"))?;
    servers.insert(SERVER_KEY.to_string(), server_entry(program));
    Ok(to_json(root))
}

pub(crate) fn remove_mcp_servers_from(text: &str) -> Result<String> {
    let mut root = parse_object(text)?;
    if let Some(servers) = root
        .as_object_mut()
        .and_then(|map| map.get_mut("mcpServers"))
        .and_then(Value::as_object_mut)
    {
        servers.remove(SERVER_KEY);
    }
    Ok(to_json(root))
}

pub(crate) fn insert_opencode_into(text: &str, program: &str) -> Result<String> {
    let mut root = parse_object(text)?;
    let map = root.as_object_mut().expect("checked object");
    let mcp = map
        .entry("mcp")
        .or_insert_with(|| Value::Object(Map::new()));
    let mcp = mcp
        .as_object_mut()
        .ok_or_else(|| anyhow!("mcp is not an object"))?;

    let servers_shape = match mcp.get("servers") {
        Some(servers) if servers.is_object() => true,
        Some(_) => return Err(anyhow!("mcp.servers is not an object")),
        None => false,
    };

    if servers_shape {
        let servers = mcp
            .get_mut("servers")
            .and_then(Value::as_object_mut)
            .expect("checked object");
        servers.insert(
            SERVER_KEY.to_string(),
            json!({ "type": "local", "command": [program] }),
        );
    } else {
        mcp.insert(
            SERVER_KEY.to_string(),
            json!({ "type": "local", "command": [program], "enabled": true }),
        );
    }
    Ok(to_json(root))
}

pub(crate) fn remove_opencode_from(text: &str) -> Result<String> {
    let mut root = parse_object(text)?;
    if let Some(mcp) = root
        .as_object_mut()
        .and_then(|map| map.get_mut("mcp"))
        .and_then(Value::as_object_mut)
    {
        mcp.remove(SERVER_KEY);
        if let Some(servers) = mcp.get_mut("servers").and_then(Value::as_object_mut) {
            servers.remove(SERVER_KEY);
        }
    }
    Ok(to_json(root))
}

pub(crate) fn server_entry(program: &str) -> Value {
    json!({ "command": program, "args": [] })
}

fn parse_object(text: &str) -> Result<Value> {
    let value: Value = if text.trim().is_empty() {
        Value::Object(Map::new())
    } else {
        serde_json::from_str(text).context("invalid JSON config")?
    };
    if !value.is_object() {
        return Err(anyhow!("config root is not a JSON object"));
    }
    Ok(value)
}

fn to_json(value: Value) -> String {
    let mut text = serde_json::to_string_pretty(&value).expect("serialisable value");
    text.push('\n');
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_insert_and_remove_preserves_other_tables_and_comments() {
        let original = "# keep me\n[other]\nkey = \"value\"\n\n[other.sub]\nx = 1\n";
        let inserted = insert_codex_into(original, "/usr/bin/parch-ops-server").unwrap();
        assert!(inserted.contains("# keep me"));
        assert!(inserted.contains("[other.sub]"));
        assert!(inserted.contains("[mcp_servers.parch-linux]"));
        assert!(inserted.contains("command = \"/usr/bin/parch-ops-server\""));
        assert!(inserted.contains("args = []"));

        let removed = remove_codex_from(&inserted).unwrap();
        assert_eq!(removed, original);
    }

    #[test]
    fn antigravity_insert_and_remove_preserves_sibling() {
        let original = r#"{
  "mcpServers": {
    "other": {
      "command": "npx"
    }
  }
}"#;
        let inserted = insert_mcp_servers_into(original, "/usr/bin/parch-ops-server").unwrap();
        let parsed: Value = serde_json::from_str(&inserted).unwrap();
        assert_eq!(parsed["mcpServers"]["other"]["command"], "npx");
        assert_eq!(
            parsed["mcpServers"][SERVER_KEY]["command"],
            "/usr/bin/parch-ops-server"
        );

        let removed = remove_mcp_servers_from(&inserted).unwrap();
        let parsed: Value = serde_json::from_str(&removed).unwrap();
        assert_eq!(parsed["mcpServers"]["other"]["command"], "npx");
        assert!(parsed["mcpServers"].get(SERVER_KEY).is_none());
    }

    #[test]
    fn opencode_handles_flat_and_servers_shapes() {
        let flat = r#"{"mcp":{"other":{"type":"local","command":["x"]}}}"#;
        let inserted = insert_opencode_into(flat, "/usr/bin/parch-ops-server").unwrap();
        let parsed: Value = serde_json::from_str(&inserted).unwrap();
        assert_eq!(
            parsed["mcp"][SERVER_KEY]["command"][0],
            "/usr/bin/parch-ops-server"
        );
        let removed = remove_opencode_from(&inserted).unwrap();
        let parsed: Value = serde_json::from_str(&removed).unwrap();
        assert!(parsed["mcp"]["other"].is_object());
        assert!(parsed["mcp"].get(SERVER_KEY).is_none());

        let servers = r#"{"mcp":{"servers":{"other":{"type":"local","command":["x"]}}}}"#;
        let inserted = insert_opencode_into(servers, "/usr/bin/parch-ops-server").unwrap();
        let parsed: Value = serde_json::from_str(&inserted).unwrap();
        assert_eq!(
            parsed["mcp"]["servers"][SERVER_KEY]["command"][0],
            "/usr/bin/parch-ops-server"
        );
        let removed = remove_opencode_from(&inserted).unwrap();
        let parsed: Value = serde_json::from_str(&removed).unwrap();
        assert!(parsed["mcp"]["servers"]["other"].is_object());
        assert!(parsed["mcp"]["servers"].get(SERVER_KEY).is_none());
    }
}
