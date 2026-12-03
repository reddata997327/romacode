//! Rust counterpart of the TypeScript module `romacode/packages/client/src/service.ts`.
//!
//! Original imports: none (module-local type definitions only).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Connection details for a local service. The URL is the only connection
/// input; no connection secrets are carried by this contract.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Endpoint {
    /// Base URL of the service.
    pub url: String,
}

/// `DiscoverOptions` - options used to discover the local service.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiscoverOptions {
    /// Absolute registration file path. Defaults to the XDG state directory.
    pub file: Option<String>,
    /// Required exact service version. The original also accepts a
    /// `(version) => boolean` predicate; this mirror stores either the
    /// literal version or a predicate marker.
    pub version: Option<VersionPredicate>,
}

/// `string | ((version: string) => boolean)`.
#[derive(Debug, Clone, PartialEq)]
pub enum VersionPredicate {
    Exact(String),
    Predicate(fn(&str) -> bool),
}

impl Default for VersionPredicate {
    fn default() -> Self {
        VersionPredicate::Exact(String::new())
    }
}

/// Reason ensuring the service requires a new process:
/// "missing" | "version-mismatch".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EnsureReason {
    #[default]
    Missing,
    VersionMismatch,
}

impl EnsureReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            EnsureReason::Missing => "missing",
            EnsureReason::VersionMismatch => "version-mismatch",
        }
    }
}

/// `EnsureOptions` - options used to ensure the local service is running.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EnsureOptions {
    pub file: Option<String>,
    pub version: Option<VersionPredicate>,
    /// Service command and arguments. Defaults to `serve --service`.
    pub command: Option<Vec<String>>,
    /// Environment variables added to the inherited service process environment.
    pub env: Vec<(String, String)>,
    /// Called once before spawning a new service process. The original is a
    /// callback; this mirror records the last observed reason.
    pub last_start_reason: Option<EnsureReason>,
}

impl EnsureOptions {
    /// `onStart(reason, previousVersion)` hook.
    pub fn onStart(&mut self, reason: EnsureReason, _previous_version: Option<&str>) {
        self.last_start_reason = Some(reason);
    }
}

/// `StopOptions` - options used to stop the local service.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StopOptions {
    /// Absolute registration file path. Defaults to the XDG state directory.
    pub file: Option<String>,
    /// How to handle persistent terminals before stopping the service:
    /// "clear" | "handoff".
    pub pty: Option<PtyStopMode>,
}

/// `pty`: "clear" | "handoff".
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PtyStopMode {
    #[default]
    Clear,
    Handoff,
}

impl PtyStopMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            PtyStopMode::Clear => "clear",
            PtyStopMode::Handoff => "handoff",
        }
    }
}

/// `Info` - contents of the local service registration file.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Info {
    /// Unique service instance identifier.
    pub id: Option<String>,
    /// Version served by the process.
    pub version: Option<String>,
    /// Base URL advertised by the service.
    pub url: String,
    /// Operating system process identifier.
    pub pid: u32,
}
