//! Task resolution (Roma: server/task_resolution.rs): how a run resolved —
//! achieved / failed / timeout — with the stop cause attached.

use romacode_server::json::{self, J};

pub fn resolve(session: &str, status: &str) -> J {
    let cause = romacode_server::agent::cancelcause::explain(session);
    json::o(vec![
        ("status", json::s(status)),
        ("cause", json::s(&cause)),
        ("goals", json::n(romacode_server::agent::goals::goal_state(session).done as f64)),
    ])
}
