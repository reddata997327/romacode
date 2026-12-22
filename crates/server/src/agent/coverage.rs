//! Coverage counters: which engine tools ran per intent, so the planner can
//! see what an intent actually touched (Roma: agent/coverage.go +
//! coverage_ledger.go collapsed to the counters; the ledger lives in
//! `coverage_ledger.rs`).

use super::runinfo::{registry_get, registry_push, Registry};
use crate::json::{self, J};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn coverage_registry() -> &'static Registry {
    static CELL: OnceLock<Registry> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

fn slot(session: &str) -> String {
    format!("{session}::coverage")
}

/// Record one engine tool run against an intent.
pub fn record_tool(session: &str, intent: &str, tool: &str) {
    registry_push(
        &slot(session),
        json::o(vec![
            ("intent", json::s(intent)),
            ("tool", json::s(tool)),
            ("at", json::n(json::now_ms())),
        ]),
    );
}

/// Distinct engine tools recorded per intent.
pub fn per_intent(session: &str) -> Vec<(String, Vec<String>)> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();
    for row in registry_get(&slot(session)) {
        let intent = row.get("intent").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let tool = row.get("tool").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let entry = map.entry(intent).or_default();
        if !entry.contains(&tool) {
            entry.push(tool);
        }
    }
    let mut out: Vec<(String, Vec<String>)> = map.into_iter().collect();
    out.sort();
    out
}

/// The `coverage_report` tool result: one line per intent.
pub fn report(session: &str) -> String {
    let rows = per_intent(session);
    if rows.is_empty() {
        return "no engine tool activity recorded yet".into();
    }
    rows.iter()
        .map(|(intent, tools)| format!("{intent}: {}", tools.join(", ")))
        .collect::<Vec<_>>()
        .join("\n")
}
