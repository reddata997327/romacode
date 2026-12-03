//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/shutdown-deadline.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Teardown } from "@romacode/util/teardown"
//!   import { Duration, Effect } from "effect"
//!
//! Bounds signal-initiated teardown: after SIGTERM or SIGINT the process gets
//! `DEADLINE` before it reports what it is stuck on and exits; a second
//! signal during teardown reports and exits at once. std cannot register
//! signal handlers, so `install` documents the original wiring and the
//! report formatting (the genuinely portable part) is fully implemented.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

use std::time::Duration;

/// After SIGTERM or SIGINT, teardown gets this long before the process
/// reports what it is stuck on and exits. (`Duration.seconds(10)`.)
pub const DEADLINE: Duration = Duration::from_secs(10);

/// The file logger batches writes for up to a second. (`Duration.millis(1_500)`.)
pub const LOG_FLUSH: Duration = Duration::from_millis(1_500);

/// One pending finalizer, as `Teardown.pending()` reported it.
#[derive(Debug, Clone)]
pub struct PendingItem {
    pub label: String,
    pub ms: u64,
}

/// Formats the stderr report written when the deadline expires or a second
/// signal arrives. Mirrors the original `report` byte for byte.
pub fn report(reason: &str, pending: &[PendingItem]) -> String {
    let lines: Vec<String> = pending
        .iter()
        .map(|item| format!("  {:.1}s  {}", item.ms as f64 / 1000.0, item.label))
        .collect();
    let mut out = Vec::with_capacity(lines.len() + 2);
    out.push(format!("{reason}; exiting. Still pending:"));
    if lines.is_empty() {
        out.push("  nothing tracked; the stuck finalizer is outside any LayerNode layer".to_string());
    } else {
        out.extend(lines);
    }
    out.push(String::new());
    out.join("\n")
}

/// State machine shared by the original signal handlers.
#[derive(Debug, Default)]
pub struct ShutdownWatch {
    started: bool,
}

impl ShutdownWatch {
    /// First SIGTERM/SIGINT: start the countdown. Returns the report to write
    /// when the deadline expires (`None` while the window is still open).
    pub fn on_signal(&mut self, signal: &str) -> Option<String> {
        if self.started {
            // A second signal during teardown reports and exits at once.
            return Some(report(&format!("received {signal} again during shutdown"), &[]));
        }
        self.started = true;
        None
    }

    pub fn started(&self) -> bool {
        self.started
    }
}

/// The original `install` effect (untraced, scoped in the caller). In
/// Effect-TS it registered `SIGTERM`/`SIGINT` -> `onSignal` and, only when a
/// terminal is attached, `SIGHUP` -> re-raise as SIGTERM (closing the
/// terminal sends SIGHUP whose default exit skips teardown; nohup and the
/// background service have no terminal). A full Rust port needs a signal
/// crate; std-only builds keep the deadline constants and report format.
pub fn install(deadline: Duration) -> ShutdownWatch {
    let _ = deadline; // the countdown itself needs signal registration
    ShutdownWatch::default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_formats_deadline_expiry() {
        let text = report("shutdown did not finish within 10s", &[PendingItem { label: "db".into(), ms: 1500 }]);
        assert_eq!(text, "shutdown did not finish within 10s; exiting. Still pending:\n  1.5s  db\n");
    }

    #[test]
    fn report_handles_empty_pending() {
        let text = report("boom", &[]);
        assert!(text.contains("nothing tracked; the stuck finalizer is outside any LayerNode layer"));
    }

    #[test]
    fn second_signal_reports_immediately() {
        let mut watch = ShutdownWatch::default();
        assert!(watch.on_signal("SIGTERM").is_none());
        let second = watch.on_signal("SIGTERM").unwrap();
        assert!(second.contains("received SIGTERM again during shutdown"));
    }
}
