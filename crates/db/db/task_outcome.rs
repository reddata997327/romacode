// Ported from `db/task_outcome.go` (119 Go LOC).
// Std/external deps: context
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct TaskOutcomeFindings {
    pub Total: i64,
    pub Confirmed: serde_json::Value,
    pub Open: serde_json::Value,
    pub FalsePositive: i64,
    pub Duplicate: i64,
    pub Critical: serde_json::Value,
    pub High: i64,
    pub Medium: i64,
    pub Low: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskOutcomeRetests {
    pub Reproduced: i64,
    pub Fixed: i64,
    pub Inconclusive: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskOutcomeTokens {
    pub InputTokens: i64,
    pub OutputTokens: i64,
    pub CacheReadTokens: i64,
    pub CacheWriteTokens: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskOutcome {
    pub TaskID: i64,
    pub Status: String,
    pub CategoryID: i64,
    pub CompanyID: i64,
    pub Findings: serde_json::Value,
    pub Retests: serde_json::Value,
    pub Tokens: serde_json::Value,
    pub ToolCalls: i64,
    pub SkillMisses: i64,
    pub WallSeconds: i64,
}

// methods on `DB` (defined in another file of this package): TaskOutcome()

// var o TaskOutcome - package-level var, see Go source
