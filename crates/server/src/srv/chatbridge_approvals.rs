//! Chat bridge approvals (Roma: server/chatbridge_approvals.rs): a channel
//! message that asks the operator for a decision parks here.

use romacode_server::agent::runinfo::{registry_get, registry_push, registry_set};
use romacode_server::json::{self, J};

pub fn request(session: &str, what: &str) -> usize {
    registry_push(
        "engine::approvals",
        json::o(vec![
            ("session", json::s(session)),
            ("what", json::s(what)),
            ("state", json::s("pending")),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

pub fn list() -> Vec<J> {
    registry_get("engine::approvals")
}

pub fn approve(id: f64) -> bool {
    set_state(id, "approved")
}

pub fn deny(id: f64) -> bool {
    set_state(id, "denied")
}

fn set_state(id: f64, state: &str) -> bool {
    let rows = registry_get("engine::approvals");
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
    registry_set("engine::approvals", out);
    n > 0
}
