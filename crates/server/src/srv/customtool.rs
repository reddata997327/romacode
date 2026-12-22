//! Custom tools (Roma: server/customtool.rs): operator-defined tool
//! mappings — a custom tool is a bash one-liner template with named
//! placeholders, registry-backed.

use romacode_server::agent::runinfo::{registry_get, registry_push, registry_set};
use romacode_server::json::{self, J};

pub fn define(session: &str, name: &str, command: &str) -> Result<J, String> {
    if name.trim().is_empty() || !name.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-') {
        return Err("tool name must be alphanumeric/-/_".into());
    }
    if !command.contains('{') {
        return Err("command template needs at least one {placeholder}".into());
    }
    let id = registry_push(
        &format!("{session}::customtools"),
        json::o(vec![
            ("name", json::s(name)),
            ("command", json::s(command)),
            ("at", json::n(json::now_ms())),
        ]),
    );
    Ok(json::o(vec![("id", json::n(id as f64)), ("name", json::s(name))]))
}

pub fn list(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::customtools"))
}

/// Expand one custom tool's template with the provided arguments.
pub fn expand(session: &str, name: &str, args: &J) -> Result<String, String> {
    let tool = list(session)
        .into_iter()
        .find(|t| t.get("name").and_then(|v| v.as_str()) == Some(name))
        .ok_or_else(|| format!("no custom tool named {name:?}"))?;
    let mut cmd = tool.get("command").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if let Some(pairs) = args.as_obj() {
        for (k, v) in pairs {
            cmd = cmd.replace(&format!("{{{k}}}"), &romacode_server::json::to_string(v).trim_matches('"').to_string());
        }
    }
    Ok(cmd)
}

pub fn remove(session: &str, name: &str) -> usize {
    let slot = format!("{session}::customtools");
    let rows = registry_get(&slot);
    let before = rows.len();
    registry_set(&slot, rows.into_iter().filter(|t| t.get("name").and_then(|v| v.as_str()) != Some(name)).collect());
    before - registry_get(&slot).len()
}
