// Ported from `db/intercept_pending_summary.go` (38 Go LOC).
// Std/external deps: context
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct InterceptPendingSummary {
    pub Total: i64,
    pub Agents: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptPendingAgent {
    pub AgentName: String,
    pub Count: i64,
}

// methods on `DB` (defined in another file of this package): TaskInterceptPendingSummary()

// var agent InterceptPendingAgent - package-level var, see Go source
