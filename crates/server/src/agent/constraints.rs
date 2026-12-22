//! Constraints: the per-run limits the engine layer runs under — step cap,
//! wall clock, work root — held per session (Roma: agent/constraints.go).
//! Data plumbing only; the values come from the caller.

use super::runinfo::{registry_get, registry_push};
use crate::json::{self, J};

/// Record the constraint set for a run.
pub fn set(session: &str, max_steps: i64, run_seconds: i64, work_root: &str) {
    registry_push(
        &format!("{session}::constraints"),
        json::o(vec![
            ("max_steps", json::n(max_steps as f64)),
            ("run_seconds", json::n(run_seconds as f64)),
            ("work_root", json::s(work_root)),
            ("at", json::n(json::now_ms())),
        ]),
    );
}

/// The latest constraint set (defaults when none was recorded).
pub fn of(session: &str) -> (i64, i64, String) {
    registry_get(&format!("{session}::constraints"))
        .last()
        .map(|c| (
            c.get("max_steps").and_then(|v| v.as_f64()).unwrap_or(40.0) as i64,
            c.get("run_seconds").and_then(|v| v.as_f64()).unwrap_or(super::taskclock::TaskClock::DEFAULT_RUN_SECONDS as f64) as i64,
            c.get("work_root").and_then(|v| v.as_str()).unwrap_or("").to_string(),
        ))
        .unwrap_or((
            super::budget::Budget::default_steps(),
            super::taskclock::TaskClock::DEFAULT_RUN_SECONDS,
            String::new(),
        ))
}
