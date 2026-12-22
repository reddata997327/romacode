//! Deferred: the deferred-work queue — items parked for later (skill notes,
//! side questions, follow-ups the current run could not take) with the skill
//! index cap (Roma: agent/deferred.go; skillIndexMax = 1200). Rows live
//! under `<session>::deferred`.

use super::runinfo::{registry_get, registry_push, registry_set};
use crate::json::{self, J};

pub const SKILL_INDEX_MAX: usize = 1200;

fn slot(session: &str) -> String {
    format!("{session}::deferred")
}

/// Park one item (`kind`: skill | question | followup).
pub fn park(session: &str, kind: &str, text: &str) -> usize {
    registry_push(
        &slot(session),
        json::o(vec![
            ("kind", json::s(kind)),
            ("text", json::s(text)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

/// Pop the oldest item of one kind (empty text removes nothing when absent).
pub fn pop(session: &str, kind: &str) -> Option<String> {
    let rows = registry_get(&slot(session));
    let mut picked: Option<(usize, String)> = None;
    for (i, r) in rows.iter().enumerate() {
        if r.get("kind").and_then(|v| v.as_str()) == Some(kind) {
            picked = Some((
                i,
                r.get("text").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            ));
            break;
        }
    }
    let (idx, text) = picked?;
    let mut kept: Vec<J> = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        if i != idx {
            kept.push(r.clone());
        }
    }
    registry_set(&slot(session), kept);
    Some(text)
}

/// The deferred skill notes for the assembly block (empty list is fine).
pub fn skill_notes(session: &str) -> Vec<J> {
    let mut out = Vec::new();
    for r in registry_get(&slot(session)) {
        if r.get("kind").and_then(|v| v.as_str()) == Some("skill") {
            out.push(json::o(vec![
                ("name", r.get("text").cloned().unwrap_or(J::Null)),
                ("description", J::Null),
            ]));
        }
    }
    out.truncate(SKILL_INDEX_MAX);
    out
}

/// Replace the deferred list wholesale (tests, resets).
pub fn clear(session: &str) {
    registry_set(&slot(session), vec![]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn park_and_pop() {
        park("t-deferred", "question", "what changed in fs.rs?");
        park("t-deferred", "skill", "api-recon");
        assert_eq!(pop("t-deferred", "question").as_deref(), Some("what changed in fs.rs?"));
        assert_eq!(pop("t-deferred", "question"), None);
        assert_eq!(pop("t-deferred", "skill").as_deref(), Some("api-recon"));
        clear("t-deferred");
    }
}
