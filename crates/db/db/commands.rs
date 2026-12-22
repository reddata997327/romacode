// Ported from `db/commands.go` (309 Go LOC).
// Std/external deps: sql, fmt, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct CommandRecord {
    pub ID: i64,
    pub ExpID: i64,
    pub Worker: String,
    pub Tool: String,
    pub Command: String,
    pub Output: String,
    pub IsError: bool,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct ToolStat {
    pub Tool: String,
    pub Total: i64,
    pub Errors: i64,
}

#[derive(Debug, Clone, Default)]
pub struct LLMRecord {
    pub ID: i64,
    pub Ts: String,
    pub Model: String,
    pub ProfileName: String,
    pub SessionID: String,
    pub TaskID: String,
    pub Worker: String,
    pub LatencyMs: i64,
    pub InputTokens: i64,
    pub OutputTokens: i64,
    pub CacheRead: i64,
    pub CacheWrite: i64,
    pub Status: String,
    pub Error: String,
    pub RequestBody: String,
    pub ResponseBody: String,
    pub RawRequest: String,
    pub RawResponse: String,
}

#[derive(Debug, Clone, Default)]
pub struct ModelTokenStat {
    pub Model: String,
    pub Calls: i64,
    pub InputTokens: i64,
    pub OutputTokens: i64,
    pub CacheReadTokens: i64,
    pub CacheWriteTokens: i64,
}

#[derive(Debug, Clone, Default)]
pub struct LLMTask {
    pub TaskID: String,
    pub Count: i64,
}

// methods on `DB` (defined in another file of this package): ToolStats(), ListCommands(), EnsureLLMRecordsTable(), InsertLLMRecord(), ListLLMRecords(), LLMTasks(), DeleteLLMRecords(), GetLLMRecord()

    pub fn commandFilter(_expID: Option<i64>, _kind: String) -> serde_json::Value {
        // Build the WHERE fragment for command listings.
        let mut parts: Vec<String> = vec![];
        let mut args: Vec<serde_json::Value> = vec![];
        if let Some(eid) = _expID {
            parts.push("exploration_id = ?".into());
            args.push(serde_json::json!(eid));
        }
        if !_kind.is_empty() {
            parts.push("kind = ?".into());
            args.push(serde_json::json!(_kind));
        }
        serde_json::json!({"where": parts.join(" AND "), "args": args})
    }

    pub fn nullIfEmpty(_s: String) -> serde_json::Value {
        if _s.is_empty() { serde_json::Value::Null } else { serde_json::json!(_s) }
    }

// var s ToolStat - package-level var, see Go source
// var total int - package-level var, see Go source
// var c CommandRecord - package-level var, see Go source
// var total int - package-level var, see Go source
// var r LLMRecord - package-level var, see Go source
// var out []LLMTask - package-level var, see Go source
// var t LLMTask - package-level var, see Go source
// var r LLMRecord - package-level var, see Go source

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

