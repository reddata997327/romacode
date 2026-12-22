//! FindingRecorder: records findings into the session findings registry with
//! dedup by fingerprint (Roma: agent/finding_recorder.go + finding_fingerprint).
//! Rows live under the `<session>::findings` registry slot.

use super::finding_fingerprint::fingerprint;
use super::runinfo::{registry_get, registry_push};
use crate::json::{self, J};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn next_ids() -> &'static Mutex<HashMap<String, i64>> {
    static IDS: OnceLock<Mutex<HashMap<String, i64>>> = OnceLock::new();
    IDS.get_or_init(|| Mutex::new(HashMap::new()))
}

pub struct FindingRecorder {
    session_id: String,
}

impl FindingRecorder {
    pub fn new(session_id: &str) -> Self {
        FindingRecorder {
            session_id: session_id.to_string(),
        }
    }

    fn slot(&self) -> String {
        format!("{}::findings", self.session_id)
    }

    /// Record stores one finding; a duplicate (same vulnclass+name) returns
    /// `-1` and changes nothing. Severity is normalized by the triage module.
    /// Reads and writes go through the runinfo registry (`registry_get` /
    /// `registry_push`), the same cell `list()` and `count()` read below.
    pub fn record(
        &self,
        vulnclass: &str,
        name: &str,
        severity: &str,
        summary: &str,
        evidence: &str,
        worker: &str,
    ) -> i64 {
        let slot = self.slot();
        let fp = fingerprint(vulnclass, name);
        let rows = registry_get(&slot);
        if rows
            .iter()
            .any(|f| f.get("fingerprint").and_then(|v| v.as_str()) == Some(fp.as_str()))
        {
            return -1; // duplicate, skipped
        }
        let id = {
            let mut counters = next_ids().lock().unwrap_or_else(|p| p.into_inner());
            let next = counters.entry(slot.clone()).or_insert_with(|| {
                rows.iter()
                    .filter_map(|f| f.get("id").and_then(|v| v.as_f64()))
                    .map(|v| v as i64)
                    .max()
                    .unwrap_or(0)
                    + 1
            });
            let id = *next;
            *next += 1;
            id
        };
        registry_push(&slot, json::o(vec![
            ("id", json::n(id as f64)),
            ("vulnclass", json::s(vulnclass)),
            ("name", json::s(name)),
            ("severity", json::s(&super::triage::normalize(severity))),
            ("priority", json::n(super::triage::priority(severity) as f64)),
            ("summary", json::s(summary)),
            ("evidence", json::s(evidence)),
            ("worker", json::s(worker)),
            ("fingerprint", json::s(&fp)),
            ("state", json::s("recorded")),
            ("at", json::n(json::now_ms())),
        ]));
        id
    }

    /// The session's findings, highest priority first.
    pub fn list(&self) -> Vec<J> {
        let mut rows = registry_get(&self.slot());
        rows.sort_by_key(|f| -f.get("priority").and_then(|v| v.as_f64()).unwrap_or(0.0) as i64);
        rows
    }

    /// Count of findings with a given severity class (or all when `sev` empty).
    pub fn count(&self, sev: &str) -> usize {
        self.list()
            .iter()
            .filter(|f| sev.is_empty() || f.get("severity").and_then(|v| v.as_str()) == Some(sev))
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_collapse() {
        let r = FindingRecorder::new("t-find");
        let a = r.record("xss", "login", "HIGH", "s", "e", "worker");
        assert_eq!(a, 1);
        assert_eq!(r.record("xss", "login", "high", "s2", "e2", "worker"), -1);
        assert_eq!(r.count(""), 1);
        assert_eq!(r.count("high"), 1);
    }
}
