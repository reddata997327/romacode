//! Discovery gate: a wordlist run records which entries it tried per route,
//! and the gate stops a second identical run of the same wordlist against the
//! same route before it starts (Roma: agent/discovery_gate.go;
//! MinDiscoveryWordlistEntries = 50). Pure bookkeeping over the registries.

use super::runinfo::{registry_get, registry_push, Registry};
use crate::json::{self, J};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

pub const MIN_DISCOVERY_WORDLIST_ENTRIES: usize = 50;

fn discovery_registry() -> &'static Registry {
    static CELL: OnceLock<Registry> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

fn slot(session: &str) -> String {
    format!("{session}::discovery")
}

/// A wordlist run against one route.
pub struct DiscoveryWordlistRun {
    pub route: String,
    pub wordlist: String,
    pub entries: usize,
    pub hits: usize,
}

/// Admit checks whether the same (route, wordlist) pair already ran to
/// completion. Returns Ok(()) to proceed, or the already-covered summary.
pub fn admit(session: &str, route: &str, wordlist: &str, entries: usize) -> Result<(), String> {
    if entries < MIN_DISCOVERY_WORDLIST_ENTRIES {
        return Err(format!(
            "wordlist too small to track ({entries} < {MIN_DISCOVERY_WORDLIST_ENTRIES} entries): run it without the gate"
        ));
    }
    let key = format!("{route}\u{1f}{wordlist}");
    for run in registry_get(&slot(session)) {
        if run.get("key").and_then(|v| v.as_str()) == Some(key.as_str()) {
            let hits = run.get("hits").and_then(|v| v.as_f64()).unwrap_or(0.0);
            return Err(format!(
                "this wordlist already ran against {route} ({} entries, {hits:.0} hits): extend the wordlist or try a different one",
                run.get("entries").and_then(|v| v.as_f64()).unwrap_or(0.0)
            ));
        }
    }
    Ok(())
}

/// Record a completed run.
pub fn record(session: &str, run: &DiscoveryWordlistRun) -> usize {
    let key = format!("{}\u{1f}{}", run.route, run.wordlist);
    registry_push(
        &slot(session),
        json::o(vec![
            ("key", json::s(&key)),
            ("route", json::s(&run.route)),
            ("wordlist", json::s(&run.wordlist)),
            ("entries", json::n(run.entries as f64)),
            ("hits", json::n(run.hits as f64)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

/// The stored coverage for a route (which wordlists already ran).
pub fn coverage_for(session: &str, route: &str) -> Vec<J> {
    registry_get(&slot(session))
        .into_iter()
        .filter(|r| r.get("route").and_then(|v| v.as_str()) == Some(route))
        .collect()
}
