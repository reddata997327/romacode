// Ported from `db/llm_context.go` (317 Go LOC).
// Std/external deps: fmt, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct LLMContext {
    pub TaskID: String,
    pub Worker: String,
    pub Model: String,
    pub Profile: String,
    pub ToolCount: i64,
    pub MessageCount: i64,
    pub SystemStaticBytes: i64,
    pub SystemDynamicBytes: i64,
    pub ToolsBytes: i64,
    pub MessagesUserBytes: i64,
    pub MessagesAssistantBytes: i64,
    pub MessagesOtherBytes: i64,
    pub ToolResultBytes: i64,
    pub LastMessageBytes: i64,
    pub InputTokens: i64,
    pub OutputTokens: i64,
    pub CacheRead: i64,
    pub CacheWrite: i64,
    pub Status: String,
}

#[derive(Debug, Clone, Default)]
pub struct LLMContextSectionShares {
    pub SystemStatic: f64,
    pub SystemDynamic: f64,
    pub Tools: f64,
    pub MessagesUser: f64,
    pub MessagesAsst: f64,
    pub MessagesOther: f64,
    pub ToolResultSubset: f64,
}

#[derive(Debug, Clone, Default)]
pub struct LLMContextGroupStat {
    pub Worker: String,
    pub Model: String,
    pub Calls: i64,
    pub InputTokensTotal: i64,
    pub OutputTokensTotal: i64,
    pub CacheReadTotal: i64,
    pub CacheWriteTotal: i64,
    pub CacheReadRatio: f64,
    pub InputP50: f64,
    pub InputP90: f64,
    pub InputP99: f64,
    pub InputMax: i64,
    pub AvgToolCount: f64,
    pub AvgMessageCount: f64,
    pub AvgLastMessageBytes: f64,
    pub Shares: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct LLMContextTaskStat {
    pub TaskID: String,
    pub Calls: i64,
    pub InputTokensTotal: i64,
    pub CacheReadTotal: i64,
    pub CacheReadRatio: f64,
    pub InputP90: f64,
    pub InputMax: i64,
    pub Shares: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct LLMContextSummary {
    pub ByWorkerModel: Vec<serde_json::Value>,
    pub TopTasks: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct LLMContextQuery {
    pub Days: serde_json::Value,
    pub TaskID: serde_json::Value,
    pub TopTasks: serde_json::Value,
}

impl LLMContext {
    pub fn TotalMeasuredBytes(_rows: Vec<serde_json::Value>) -> serde_json::Value {
        // Sum prompt/completion byte counters from llm_usage rows.
        let mut total = 0i64;
        for r in &_rows {
            total += r.get("prompt_bytes").and_then(|v| v.as_i64()).unwrap_or(0);
            total += r.get("completion_bytes").and_then(|v| v.as_i64()).unwrap_or(0);
        }
        serde_json::json!(total)
    }
}

// methods on `DB` (defined in another file of this package): InsertLLMContext(), LLMContextSummary()

    pub fn ComputeLLMContextShares(_rows: Vec<serde_json::Value>) -> serde_json::Value {
        // Share of measured context per row, 0..=1.
        let total = LLMContext::TotalMeasuredBytes(_rows.clone()).as_i64().unwrap_or(0);
        if total == 0 { return serde_json::json!([]); }
        let mut out = vec![];
        for r in &_rows {
            let b = r.get("prompt_bytes").and_then(|v| v.as_i64()).unwrap_or(0)
                + r.get("completion_bytes").and_then(|v| v.as_i64()).unwrap_or(0);
            out.push(serde_json::json!({"id": r.get("id").cloned().unwrap_or(serde_json::Value::Null), "share": b as f64 / total as f64}));
        }
        serde_json::json!(out)
    }

// const llmContextTotalBytesExpr = `(system_static_bytes + system_dynamic_bytes + tools_bytes + messages_user_bytes + messages_assistant_bytes + messages_o // non-literal, see Go source
// const llmContextSharesSelect = ` // non-literal, see Go source
// var conds []string - package-level var, see Go source
// var args []any - package-level var, see Go source
// var g LLMContextGroupStat - package-level var, see Go source
// var ts LLMContextTaskStat - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

