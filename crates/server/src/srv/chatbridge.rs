//! Chat bridge (Roma: server/chatbridge.rs): connect an external chat
//! channel to a session; the bridge registry holds the mappings, the
//! messages flow through the deferred queue.

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn connect(channel: &str, session: &str) -> usize {
    registry_push(
        "engine::chatbridges",
        json::o(vec![
            ("channel", json::s(channel)),
            ("session", json::s(session)),
            ("connected", json::b(true)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

pub fn list() -> Vec<J> {
    registry_get("engine::chatbridges")
}

/// Inbound message from a channel: parked as a question on the session.
pub fn inbound(channel: &str, text: &str) -> Option<J> {
    let bridge = list()
        .into_iter()
        .find(|b| b.get("channel").and_then(|v| v.as_str()) == Some(channel))?;
    let session = bridge.get("session").and_then(|v| v.as_str())?.to_string();
    romacode_server::agent::deferred::park(&session, "question", text);
    Some(json::o(vec![("session", json::s(&session)), ("parked", json::b(true))]))
}
