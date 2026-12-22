//! Terminal reason: maps the provider's finish reason of a run's last step
//! onto the operator-facing note in the run trail (Roma:
//! agent/terminalreason.go). This is stop-reason telemetry — what happened —
//! kept factual and short.

use crate::json::{self, J};

/// The note for a finish reason (stop telemetry, no coaching text).
pub fn note(finish: &str) -> &'static str {
    match finish {
        "stop" | "end_turn" => "run finished normally",
        "tool_calls" | "tool-calls" => "run finished with pending tool calls",
        "length" | "max_tokens" => "run stopped at the provider's output limit",
        "content_filter" => "the provider applied its output filter and stopped the run",
        _ => "run stopped with an unmapped finish reason",
    }
}

/// Record the terminal reason of a session's run in the registry.
pub fn record(session: &str, finish: &str) -> usize {
    super::runinfo::registry_push(
        &format!("{session}::terminal"),
        json::o(vec![
            ("finish", json::s(finish)),
            ("note", json::s(note(finish))),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

/// The recorded terminal reasons of a session.
pub fn trail(session: &str) -> Vec<J> {
    super::runinfo::registry_get(&format!("{session}::terminal"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_are_factual() {
        assert_eq!(note("stop"), "run finished normally");
        assert!(note("length").contains("output limit"));
        assert!(note("whatever").contains("unmapped"));
    }
}
