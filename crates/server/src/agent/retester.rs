//! Retester: re-runs one completed intent once to check the conclusion
//! reproduces (Roma: agent/retester.go). The flag lives under
//! `<session>::retests`; the runner reads it and re-enters the worker.

use super::runinfo::{registry_get, registry_push};
use crate::json::{self, J};

/// Mark an intent for a verification re-run.
pub fn mark(session: &str, intent_payload: &str) -> usize {
    registry_push(
        &format!("{session}::retests"),
        json::o(vec![
            ("intent", json::s(intent_payload)),
            ("runs", json::n(0.0)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

/// The intents currently marked for re-test.
pub fn pending(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::retests"))
        .into_iter()
        .filter(|r| r.get("runs").and_then(|v| v.as_f64()).unwrap_or(0.0) < 1.0)
        .collect()
}

/// Count the re-run of one intent (its `runs` moves past 1).
pub fn count_run(session: &str, intent_payload: &str) {
    let slot = format!("{session}::retests");
    let mut rows = super::runinfo::registry_get(&slot);
    for r in rows.iter_mut() {
        if r.get("intent").and_then(|v| v.as_str()) == Some(intent_payload) {
            let runs = r.get("runs").and_then(|v| v.as_f64()).unwrap_or(0.0) + 1.0;
            r.set("runs", crate::json::n(runs));
        }
    }
    super::runinfo::registry_set(&slot, rows);
}
