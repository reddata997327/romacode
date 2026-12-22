//! Finding retests (Roma: server/finding_retests.rs): schedule a finding
//! for a verification re-run through the agent retester.

use romacode_server::json::{self, J};

pub fn schedule(session: &str, task_id: i64, finding_id: i64) -> J {
    let intent = format!("verify finding #{finding_id} of task {task_id}");
    romacode_server::agent::retester::mark(session, &intent);
    json::o(vec![
        ("finding_id", json::n(finding_id as f64)),
        ("scheduled", json::b(true)),
    ])
}

pub fn pending(session: &str) -> Vec<J> {
    romacode_server::agent::retester::pending(session)
}
