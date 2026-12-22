//! Ask-the-operator channel (Roma: server/ask_operator.rs): a run can park
//! a question for the human; the roma deferred queue holds it until the
//! operator reads the session.

use romacode_server::json::{self, J};

/// AskOperator: park a question and return the document the API serves.
pub fn ask(session: &str, question: &str) -> J {
    let id = romacode_server::agent::deferred::park(session, "question", question);
    json::o(vec![
        ("id", json::n(id as f64)),
        ("sessionID", json::s(session)),
        ("question", json::s(question)),
        ("answered", json::b(false)),
    ])
}

/// The parked questions of a session.
pub fn pending(session: &str) -> Vec<J> {
    romacode_server::agent::runinfo::registry_get(&format!("{session}::deferred"))
        .into_iter()
        .filter(|q| q.get("kind").and_then(|v| v.as_str()) == Some("question"))
        .collect()
}
