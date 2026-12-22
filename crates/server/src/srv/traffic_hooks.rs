//! Traffic hooks (Roma: server/traffic_hooks.rs): the record/replay hook
//! registry — a hook maps one request signature to a canned response the
//! engine layer serves during replays.

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn list(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::traffic_hooks"))
}

pub fn add(session: &str, signature: &str, response: &str) -> usize {
    registry_push(
        &format!("{session}::traffic_hooks"),
        json::o(vec![
            ("signature", json::s(signature)),
            ("response", json::s(response)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

pub fn find(session: &str, signature: &str) -> Option<String> {
    list(session)
        .iter()
        .find(|h| h.get("signature").and_then(|v| v.as_str()) == Some(signature))
        .and_then(|h| h.get("response").and_then(|v| v.as_str()))
        .map(String::from)
}
