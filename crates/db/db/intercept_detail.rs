// Ported from `db/intercept_detail.go` (183 Go LOC).
// Std/external deps: sql, json, fmt, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

#[derive(Debug, Clone, Default)]
pub struct InterceptContextEntry {
    pub Kind: String,
    pub Tool: String,
    pub ToolUseID: String,
    pub Text: String,
    pub IsError: bool,
    pub Truncated: bool,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptAudit {
    pub RunID: String,
    pub ToolUseID: String,
    pub Correlation: serde_json::Value,
    pub InputDigest: String,
    pub UserMessage: String,
    pub UserTruncated: bool,
    pub Context: Vec<serde_json::Value>,
    pub ContextTruncated: bool,
    pub CapturedAt: String,
    pub ModelFallback: bool,
    pub ModelInput: serde_json::Value,
    pub ModelInputDigest: String,
    pub InitialAction: String,
    pub InitialReason: String,
    pub EffectiveAction: String,
    pub DecisionReason: String,
    pub RuleName: String,
    pub ConfigDigest: String,
    pub ProfileID: i64,
    pub JudgeAnswers: Vec<serde_json::Value>,
    pub ExecutionStatus: String,
    pub Output: String,
    pub OutputTruncated: bool,
    pub ExecutionEndedAt: Option<Box<String>>,
    pub Targets: Vec<serde_json::Value>,
    pub MergedAsk: bool,
    pub Approver: String,
    pub ApproverAddr: String,
}

#[derive(Debug, Clone, Default)]
pub struct JudgeAnswer {
    pub ID: String,
    pub Answer: String,
    pub Evidence: String,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptTarget {
    pub Host: String,
    pub Port: serde_json::Value,
    pub Kind: String,
    pub ResolvedIPs: Vec<String>,
    pub Resolver: String,
    pub ResolvedAt: String,
    pub PinID: i64,
    pub PinVersion: i64,
    pub PinnedIPs: Vec<String>,
    pub Reason: serde_json::Value,
    pub Outcome: serde_json::Value,
    pub NameOnlyEffective: bool,
    pub ExemptVoid: bool,
    pub RedirectFrom: String,
}

#[derive(Debug, Clone, Default)]
pub struct InterceptDetail {
    pub Audit: Option<Box<serde_json::Value>>,
}

// methods on `DB` (defined in another file of this package): GetInterceptDetail(), ResolveIntercept(), ResolveInterceptBy(), CompleteIntercept()

// var out InterceptDetail - package-level var, see Go source
// var raw []byte - package-level var, see Go source
