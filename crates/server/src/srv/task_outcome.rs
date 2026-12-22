//! Task outcome (Roma: server/task_outcome.rs): the terminal outcome row a
//! finished task carries.

use romacode_server::json::{self, J};

pub fn outcome(status: &str, detail: &str) -> J {
    json::o(vec![
        ("status", json::s(status)),
        ("detail", json::s(detail)),
        ("at", json::s(&super::util::now_iso())),
    ])
}

pub fn is_terminal(status: &str) -> bool {
    matches!(status, "done" | "failed" | "timeout")
}
