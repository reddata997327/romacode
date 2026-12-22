//! AbortCause: why a run stopped (user interrupt / clock / budget / provider
//! error), recorded once per session and used by the wrap-up text
//! (Roma: agent/cancelcause.go).

use super::runinfo::{registry_get, registry_push};
use crate::json::{self, J};

/// Record one stop cause for a session (the first one wins).
pub fn record(session: &str, cause: &str, detail: &str) {
    if cause_of(session).is_some() {
        return;
    }
    registry_push(
        &format!("{session}::causes"),
        json::o(vec![
            ("cause", json::s(cause)),
            ("detail", json::s(detail)),
            ("at", json::n(json::now_ms())),
        ]),
    );
}

/// The recorded cause, if any.
pub fn cause_of(session: &str) -> Option<String> {
    registry_get(&format!("{session}::causes"))
        .first()
        .and_then(|c| c.get("cause").and_then(|v| v.as_str()))
        .map(String::from)
}

/// The wrap-up line for the cause (a stop report, not a policy text).
pub fn explain(session: &str) -> String {
    match cause_of(session) {
        Some(c) => {
            let causes = registry_get(&format!("{session}::causes"));
            let detail = causes
                .first()
                .and_then(|c| c.get("detail").and_then(|v| v.as_str()))
                .unwrap_or("");
            format!("run stopped ({c}): {detail}")
        }
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_cause_wins() {
        record("t-cause", "clock", "run_seconds elapsed");
        record("t-cause", "budget", "steps exhausted");
        assert_eq!(cause_of("t-cause").as_deref(), Some("clock"));
        assert!(explain("t-cause").contains("run_seconds"));
    }
}
