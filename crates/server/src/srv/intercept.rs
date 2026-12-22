//! Intercept queue (Roma: server/intercept.rs): requests parked for manual
//! inspection before the engine repeats them. Registry-backed.

use romacode_server::agent::runinfo::{registry_get, registry_push, registry_set};
use romacode_server::json::{self, J};

pub fn list(session: &str) -> Vec<J> {
    registry_get(&format!("{session}::intercept"))
}

/// Park one request for review.
pub fn park(session: &str, tool: &str, args: &J) -> usize {
    registry_push(
        &format!("{session}::intercept"),
        json::o(vec![
            ("tool", json::s(tool)),
            ("args", args.clone()),
            ("state", json::s("pending")),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

/// Approve one parked request.
pub fn approve(session: &str, id: f64) -> bool {
    set_state(session, id, "approved")
}

/// Discard one parked request.
pub fn discard(session: &str, id: f64) -> bool {
    set_state(session, id, "discarded")
}

fn set_state(session: &str, id: f64, state: &str) -> bool {
    let slot = format!("{session}::intercept");
    let rows = registry_get(&slot);
    let mut n = 0;
    let mut out: Vec<J> = Vec::new();
    for r in rows {
        let mut r = r;
        if r.get("id").and_then(|v| v.as_f64()) == Some(id) {
            r.set("state", json::s(state));
            n += 1;
        }
        out.push(r);
    }
    registry_set(&slot, out);
    n > 0
}
