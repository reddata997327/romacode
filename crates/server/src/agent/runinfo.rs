//! RunInfo: per-run metadata and the small shared helpers the agent layer
//! uses (text truncation, the session-keyed registries that hold goals /
//! intents / facts / findings in memory, keyed by the roma session id).
//! The registries are process-local by design — the persistent side of a
//! session stays in the roma store and the SQL memory.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Truncates `text` to `max` characters, marking the cut (Roma: db::util::trunc).
pub fn trunc(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_string();
    }
    let cut: String = text.chars().take(max).collect();
    format!("{cut}…")
}

/// A generic session-keyed registry: `session id -> rows`. Each agent-layer
/// store (goals, facts, findings, …) holds its own one.
pub type Registry = Mutex<HashMap<String, Vec<crate::json::J>>>;

fn registry_cell() -> &'static Registry {
    static CELL: OnceLock<Registry> = OnceLock::new();
    CELL.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Read-only view of one registry slot.
pub fn registry_get(key: &str) -> Vec<crate::json::J> {
    registry_cell()
        .lock()
        .unwrap()
        .get(key)
        .cloned()
        .unwrap_or_default()
}

/// Appends a row to a registry slot and returns its 1-based index.
pub fn registry_push(key: &str, row: crate::json::J) -> usize {
    let mut cell = registry_cell().lock().unwrap();
    let slot = cell.entry(key.to_string()).or_default();
    slot.push(row);
    slot.len()
}

/// Replaces every row of a registry slot.
pub fn registry_set(key: &str, rows: Vec<crate::json::J>) {
    registry_cell()
        .lock()
        .unwrap()
        .insert(key.to_string(), rows);
}

/// Removes every row matching `predicate` from a registry slot.
pub fn registry_retain<F>(key: &str, predicate: F)
where
    F: Fn(&crate::json::J) -> bool,
{
    let mut cell = registry_cell().lock().unwrap();
    if let Some(slot) = cell.get_mut(key) {
        slot.retain(predicate);
    }
}

/// One agent run's metadata: what ran, on which model, how far it got.
#[derive(Debug, Clone)]
pub struct RunInfo {
    pub session_id: String,
    pub worker: String,
    pub provider_id: String,
    pub model_id: String,
    pub started_ms: f64,
    pub steps: usize,
    pub outcome: String,
}

impl RunInfo {
    pub fn new(session_id: &str, worker: &str) -> Self {
        RunInfo {
            session_id: session_id.to_string(),
            worker: worker.to_string(),
            provider_id: String::new(),
            model_id: String::new(),
            started_ms: crate::json::now_ms(),
            steps: 0,
            outcome: "running".into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trunc_marks_the_cut() {
        assert_eq!(trunc("short", 10), "short");
        let long = "a".repeat(50);
        assert_eq!(trunc(&long, 10).chars().count(), 11);
        assert!(trunc(&long, 10).ends_with('…'));
    }

    #[test]
    fn registries_are_session_keyed() {
        registry_set("s1", vec![]);
        assert_eq!(registry_push("s1", crate::json::s("x")), 1);
        assert_eq!(registry_get("s1").len(), 1);
        registry_retain("s1", |_| false);
        assert!(registry_get("s1").is_empty());
        registry_set("s1", vec![]);
    }
}
