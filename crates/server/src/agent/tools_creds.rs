//! Credentials registry: names plus masked secrets, so a run can remember a
//! credential reference without ever echoing the secret back into the model
//! context (Roma: agent/tools_creds.go). Rows live under
//! `<session>::creds` as `{name, hint, at}`; the hint is the masked form.

use super::runinfo::{registry_get, registry_push, registry_set};
use crate::json::{self, J};

fn slot(session: &str) -> String {
    format!("{session}::creds")
}

/// Mask renders the storable hint: first 2 and last 2 characters only.
pub fn mask(secret: &str) -> String {
    let chars: Vec<char> = secret.chars().collect();
    match chars.len() {
        0 => "(empty)".into(),
        1..=4 => "*".repeat(chars.len()),
        _ => format!("{}…{}", chars[..2].iter().collect::<String>(), chars[chars.len() - 2..].iter().collect::<String>()),
    }
}

/// Store one credential reference (the secret never leaves this call).
pub fn store(session: &str, name: &str, secret: &str) -> Result<String, String> {
    if name.trim().is_empty() {
        return Err("creds_store: name is required".into());
    }
    let mut rows = registry_get(&slot(session));
    rows.retain(|c| c.get("name").and_then(|v| v.as_str()) != Some(name));
    registry_set(&slot(session), rows);
    let at = registry_push(
        &slot(session),
        json::o(vec![
            ("name", json::s(name)),
            ("hint", json::s(&mask(secret))),
            ("at", json::n(json::now_ms())),
        ]),
    );
    Ok(format!("credential `{name}` stored as row #{at} (masked: {})", mask(secret)))
}

/// Look up the masked reference of one credential.
pub fn lookup(session: &str, name: &str) -> Result<String, String> {
    for c in registry_get(&slot(session)) {
        if c.get("name").and_then(|v| v.as_str()) == Some(name) {
            let hint = c.get("hint").and_then(|v| v.as_str()).unwrap_or("?");
            return Ok(format!("credential `{name}`: {hint}"));
        }
    }
    Err(format!("no credential named {name:?} is stored"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_masked() {
        assert_eq!(mask("sk-abcdefgh"), "sk…gh");
        assert_eq!(mask("abc"), "***");
        store("t-creds", "api-key", "sk-abcdefgh").unwrap();
        assert!(lookup("t-creds", "api-key").unwrap().contains("sk…gh"));
        assert!(!lookup("t-creds", "api-key").unwrap().contains("abcdefgh"));
    }
}
