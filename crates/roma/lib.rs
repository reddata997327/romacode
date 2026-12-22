//! Roma — AI autonomous penetration testing system.
//! Pure-Rust port of the Go tree `Roma-pure` (389 Go files -> same-folder
//! `.rs` modules). Package roots (`mod.rs`) replace Go package clauses.
//!
//! RomaCode port of the Roma engine core. Since the structure split the
//! engine modules are standalone crates (`crates/archivestore`,
//! `crates/chatbridge`, `crates/config`, `crates/db`, `crates/egress`,
//! `crates/enrich`, `crates/evidence`, `crates/ghidra`, `crates/guard`,
//! `crates/intercept`, `crates/knowledge`, `crates/llmpool`,
//! `crates/llmrec`, `crates/mcphttp`, `crates/notify`, `crates/report`,
//! `crates/sandbox`, `crates/sidequestion`, `crates/traffic`), the `agent`
//! layer lives in the one server (`romacode-server/src/agent`) and the
//! engine HTTP surface is `romacode-server/src/srv`. This crate carries the
//! shared engine types every module links against — `RomaError`, `Ctx`,
//! `Result` — plus `triage.rs`, the severity gate the report layer uses.
//!
//! Core engine path (hand-written, live): config -> db (SQLite store with the
//! PostgreSQL schema ported) -> llmpool (provider failover chain) ->
//! agent (planner/worker loop) -> report. The other module crates carry a
//! per-file `STATUS:` header — `real implementation`, `partial
//! implementation` (body notes say what is simplified), or `typed port` —
//! see `AUDIT-RUST-PORT.md` at the workspace root for the full map.

#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(clippy::all)]
#![allow(unused_attributes)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_parens)]
#![allow(path_statements)]
#![allow(unreachable_patterns)]
#![allow(unused_braces)]
#![allow(unused_labels)]
#![allow(unused_must_use)]

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

// triage: the severity gate (`crates/report` links it as `crate::triage`).
pub mod triage;

/// Error type shared across the port (Go `error`).
#[derive(Debug, Clone)]
pub struct RomaError(pub String);

impl fmt::Display for RomaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for RomaError {}

impl From<rusqlite::Error> for RomaError {
    fn from(e: rusqlite::Error) -> Self { RomaError(format!("sqlite: {e}")) }
}
impl From<serde_json::Error> for RomaError {
    fn from(e: serde_json::Error) -> Self { RomaError(format!("json: {e}")) }
}
impl From<std::io::Error> for RomaError {
    fn from(e: std::io::Error) -> Self { RomaError(format!("io: {e}")) }
}
impl From<reqwest::Error> for RomaError {
    fn from(e: reqwest::Error) -> Self { RomaError(format!("http: {e}")) }
}
impl From<String> for RomaError {
    fn from(e: String) -> Self { RomaError(e) }
}
impl From<&str> for RomaError {
    fn from(e: &str) -> Self { RomaError(e.to_string()) }
}

/// rustc_version_hint reports the compiler family for the banner (Go:
/// runtime.Version()).
pub fn rustc_version_hint() -> &'static str {
    option_env!("RUSTC_VERSION").unwrap_or("rustc")
}

pub type Result<T> = std::result::Result<T, RomaError>;

/// Cancellation context (Go `context.Context`): cooperative cancel + deadline.
#[derive(Debug, Clone, Default)]
pub struct Ctx {
    cancelled: Arc<AtomicBool>,
    deadline: Option<Instant>,
}

impl Ctx {
    pub fn new() -> Self { Self::default() }

    pub fn with_timeout(secs: u64) -> Self {
        Self { cancelled: Arc::new(AtomicBool::new(false)), deadline: Some(Instant::now() + std::time::Duration::from_secs(secs)) }
    }

    pub fn cancel(&self) { self.cancelled.store(true, Ordering::SeqCst); }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
            || self.deadline.map(|d| Instant::now() >= d).unwrap_or(false)
    }

    pub fn err_if_cancelled(&self) -> Result<()> {
        if self.is_cancelled() {
            Err(RomaError("context canceled".into()))
        } else {
            Ok(())
        }
    }

    /// Time left until the deadline (None when no deadline is set); zeroes out
    /// once the deadline has passed. Callers derive per-operation budgets from
    /// this (e.g. intercept's bounded dial); additive accessor, no existing
    /// signature touched.
    pub fn remaining(&self) -> Option<std::time::Duration> {
        self.deadline.map(|d| d.saturating_duration_since(Instant::now()))
    }
}
