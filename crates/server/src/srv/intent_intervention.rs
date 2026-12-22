//! Intent intervention (Roma: server/intent_intervention.rs): pause one
//! intent mid-run (the worker loop checks the flag between steps).

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn pause(session: &str, intent: &str) -> usize {
    registry_push(
        &format!("{session}::interventions"),
        json::o(vec![
            ("intent", json::s(intent)),
            ("action", json::s("pause")),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

pub fn is_paused(session: &str, intent: &str) -> bool {
    registry_get(&format!("{session}::interventions"))
        .into_iter()
        .any(|i| {
            i.get("intent").and_then(|v| v.as_str()) == Some(intent)
                && i.get("action").and_then(|v| v.as_str()) == Some("pause")
        })
}
