//! Scope sync (Roma: server/sync_scopesentry.rs): the registry-backed list
//! of scope entries the engine consults before a target probe. "Coverage
//! scope" labels here describe data provenance, nothing is enforced at the
//! model layer.

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn list() -> Vec<J> {
    registry_get("engine::scopes")
}

pub fn add(entry: &str) -> usize {
    registry_push(
        "engine::scopes",
        json::o(vec![("entry", json::s(entry)), ("at", json::n(json::now_ms()))]),
    )
}

pub fn contains(host: &str) -> bool {
    list().iter().any(|s| {
        s.get("entry")
            .and_then(|v| v.as_str())
            .is_some_and(|e| e == host || host.ends_with(&format!(".{e}")))
    })
}
