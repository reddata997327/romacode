//! Server-side side questions (Roma: server/side_questions.rs).

pub use romacode_server::agent::side_questions::handle;

/// GET /api/side-questions?session=<id> — parked questions.
pub fn parked(session: &str) -> romacode_server::json::J {
    romacode_server::json::o(vec![(
        "items",
        romacode_server::json::J::Arr(romacode_server::agent::deferred::skill_notes(session)),
    )])
}
