// Ported from `db/tool_usage.go` (58 Go LOC).
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct ToolUsage {
    pub ToolKey: String,
    pub AgentKey: String,
    pub TaskID: i64,
    pub ExplorationID: i64,
    pub IntentID: i64,
    pub SessionID: String,
}

// methods on `DB` (defined in another file of this package): InsertToolUsage(), ToolUsageCounts()

// var key string - package-level var, see Go source
// var calls int - package-level var, see Go source
