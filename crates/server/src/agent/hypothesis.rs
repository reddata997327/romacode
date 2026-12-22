//! Hypotheses: a run can register an assumption, verify or close it with a
//! fact (Roma: agent/hypothesis.go). Rows live under
//! `<session>::hypotheses` as `{id, text, state(open|confirmed|closed), fact_id}`.

use super::runinfo::{registry_get, registry_push, registry_set};
use crate::json::{self, J};

fn slot(session: &str) -> String {
    format!("{session}::hypotheses")
}

/// Register a hypothesis (state `open`).
pub fn open(session: &str, text: &str) -> usize {
    registry_push(
        &slot(session),
        json::o(vec![
            ("id", json::n(registry_get(&slot(session)).len() as f64 + 1.0)),
            ("text", json::s(text)),
            ("state", json::s("open")),
            ("fact_id", J::Null),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

/// Confirm one hypothesis with the fact id that proved it.
pub fn confirm(session: &str, hypothesis_id: f64, fact_id: usize) -> bool {
    set_state(session, hypothesis_id, "confirmed", fact_id)
}

/// Close one hypothesis (the fact disproved it or it became irrelevant).
pub fn close(session: &str, hypothesis_id: f64, fact_id: usize) -> bool {
    set_state(session, hypothesis_id, "closed", fact_id)
}

fn set_state(session: &str, hypothesis_id: f64, state: &str, fact_id: usize) -> bool {
    let mut rows = registry_get(&slot(session));
    let mut done = false;
    for h in rows.iter_mut() {
        if h.get("id").and_then(|v| v.as_f64()) == Some(hypothesis_id) {
            h.set("state", json::s(state));
            h.set("fact_id", json::n(fact_id as f64));
            done = true;
        }
    }
    if done {
        registry_set(&slot(session), rows);
    }
    done
}

/// Every open hypothesis (the planner wrap-up mentions them).
pub fn open_list(session: &str) -> Vec<J> {
    registry_get(&slot(session))
        .into_iter()
        .filter(|h| h.get("state").and_then(|v| v.as_str()) == Some("open"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hypothesis_lifecycle() {
        let id = open("t-hyp", "the gate is constant") as f64;
        assert_eq!(open_list("t-hyp").len(), 1);
        assert!(confirm("t-hyp", id, 3));
        assert!(open_list("t-hyp").is_empty());
    }
}
