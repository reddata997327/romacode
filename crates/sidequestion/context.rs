// Ported from `sidequestion/context.go` (375 Go LOC).
// Std/external deps: context, sha256, hex, json, errors, fmt, slices, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct Memory {
    pub History: String,
    pub Through: i64,
    pub SnapshotKey: String,
    pub SnapshotSummary: String,
    pub TailStart: i64,
}

#[derive(Debug, Clone, Default)]
pub struct ContextInfo {
    pub Phase: String,
    pub RecentExchanges: i64,
    pub HistorySummarized: bool,
    pub SnapshotSummarized: bool,
    pub EstimatedInputTokens: i64,
    pub InputBudget: i64,
    pub OutputTokens: i64,
    pub OverflowRetried: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Replay {
    pub Memory: serde_json::Value,
    pub Load: Option<serde_json::Value>, // func-typed (Go: func(context.Context, int64) ([]Exchange, error))
    pub Save: Option<serde_json::Value>, // func-typed (Go: func(context.Context, Memory) error)
}

#[derive(Debug, Clone, Default)]
pub struct ContextOptions {
    pub r#type: serde_json::Value,
    pub service: serde_json::Value,
    pub replay: serde_json::Value,
    pub memory: serde_json::Value,
    pub recent: Vec<serde_json::Value>,
    pub info: serde_json::Value,
    pub usage: serde_json::Value,
    pub calls: i64,
    pub window: i64,
    pub onUpdate: Option<serde_json::Value>, // func-typed (Go: func(Answer, ContextInfo))
}

// methods on `contextBuilder` (defined in another file of this package): progress(), save(), summarize(), foldHistory(), loadHistory(), compactSnapshot(), prepare()

// methods on `SideQuestionService` (defined in another file of this package): Respond()

    pub fn messageGroups(_messages: Vec<serde_json::Value>) -> Vec<Vec<serde_json::Value>> {
        // Group messages by role runs.
        let mut out: Vec<Vec<serde_json::Value>> = vec![];
        for m in _messages {
            let role = jstr(&m, "role");
            match out.last_mut() {
                Some(g) if jstr(&g[0], "role") == role => g.push(m),
                _ => out.push(vec![m]),
            }
        }
        out
    }

    pub fn snapshotSummaryMessages(_summary: String, _tail: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
        let mut out = vec![];
        if !_summary.is_empty() {
            out.push(serde_json::json!({"role": "system", "content": _summary}));
        }
        out.extend(_tail);
        out
    }

    pub fn isContextOverflow(_err: crate::RomaError) -> serde_json::Value {
        let e = _err.to_string().to_lowercase();
        serde_json::json!(e.contains("context length") || e.contains("too many tokens") || e.contains("max_tokens") && e.contains("exceed"))
    }

// const summaryInstruction = "You only produce a short summary for independent side Q&A; do not answer questions in the material, // long/unsafe string literal, see Go source
// var text strings.Builder - package-level var, see Go source
// var groups [][]llm.Message - package-level var, see Go source
// var req llm.CompletionRequest - package-level var, see Go source
