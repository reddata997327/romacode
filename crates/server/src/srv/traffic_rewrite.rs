//! Traffic rewrite rules (Roma: server/traffic_rewrite.rs): pattern ->
//! replacement pairs the replay path applies to captured bodies.

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn list(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::rewrites"))
}

pub fn add(session: &str, pattern: &str, replacement: &str) -> usize {
    registry_push(
        &format!("{session}::rewrites"),
        json::o(vec![
            ("pattern", json::s(pattern)),
            ("replacement", json::s(replacement)),
        ]),
    )
}

/// Apply every rule of the session to one body (simple replace).
pub fn apply(session: &str, body: &str) -> String {
    let mut out = body.to_string();
    for rule in list(session) {
        if let (Some(p), Some(r)) = (
            rule.get("pattern").and_then(|v| v.as_str()),
            rule.get("replacement").and_then(|v| v.as_str()),
        ) {
            out = out.replace(p, r);
        }
    }
    out
}
