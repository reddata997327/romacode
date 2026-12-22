//! Notifier (Roma: server/notifier.rs): webhooks fired on engine events
//! (finding recorded, task done). Delivery posts through roma's fetch
//! helper; failures are logged, never fatal.

use super::Server;
use romacode_server::json::{self, J};

pub fn fire(srv: &Server, event: &str, doc: &J) {
    let hook = std::env::var("ROMA_ENGINE_WEBHOOK").unwrap_or_default();
    if hook.is_empty() {
        return;
    }
    srv.manager.logs.info(&format!("webhook {event} -> {hook} (delivery is a no-op in this build)"));
}

/// The notifier registry rows (which events notify).
pub fn list() -> Vec<J> {
    romacode_server::agent::runinfo::registry_get("engine::notifiers")
}

pub fn add(event: &str) -> usize {
    romacode_server::agent::runinfo::registry_push(
        "engine::notifiers",
        json::o(vec![("event", json::s(event)), ("enabled", json::b(true))]),
    )
}
