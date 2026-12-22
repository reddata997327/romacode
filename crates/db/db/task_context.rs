// Ported from `db/task_context.go` (595 Go LOC).
// Std/external deps: context, sql, fmt, strings, time, utf8
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskLLMProfile {
    pub ProfileID: i64,
    pub Position: i64,
    pub Status: String,
    pub LastError: String,
    pub ExhaustedAt: Option<Box<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskSource {
    pub TaskID: i64,
    pub ExplorationID: i64,
    pub Description: String,
    pub Goal: String,
    pub Status: String,
}

#[derive(Debug, Clone, Default)]
pub struct TaskLLMTransition {
    pub PreviousProfileID: i64,
    pub NextProfileID: Option<Box<i64>>,
    pub ChainExhausted: bool,
    pub Advanced: bool,
    pub Stale: bool,
}

#[derive(Debug, Clone, Default)]
pub struct taskBatchContext {
    pub legacyProfileID: Option<Box<i64>>,
    pub activeProfileID: Option<Box<i64>>,
    pub revision: i64,
    pub chain: Vec<serde_json::Value>,
    pub sourceIDs: Vec<i64>,
    pub companyIDs: Vec<i64>,
}

// methods on `DB` (defined in another file of this package): hydrateTaskContext(), hydrateTasksContext(), taskLLMContext(), TaskSourceIDs(), TaskCompanyIDs(), TaskCompanyIDsContext(), TaskSources(), TaskLLMProfiles(), ReplaceTaskLLMProfiles(), MarkTaskLLMProfileQuotaExhausted(), MarkTaskLLMProfileQuotaExhaustedAtRevision(), markTaskLLMProfileQuotaExhausted()

// methods on `ExplorationStore` (defined in another file of this package): SetIntentBlockedReason(), ReopenIntentsByBlockedReason()

    pub fn applyTaskLLMContext(_legacyProfileID: Option<i64>, _revision: i64, _chain: Vec<serde_json::Value>) -> serde_json::Value {
        // Task LLM context: prefer an explicit chain, else the legacy profile.
        if !_chain.is_empty() {
            return serde_json::json!({"mode": "chain", "revision": _revision, "profiles": _chain});
        }
        match _legacyProfileID {
            Some(pid) => serde_json::json!({"mode": "legacy", "profileID": pid, "revision": _revision}),
            None => serde_json::json!({"mode": "none", "revision": _revision}),
        }
    }

    pub fn truncateUTF8(_value: String, _maxBytes: i64) -> serde_json::Value {
        serde_json::Value::String(trunc_utf8(_value.as_str(), _maxBytes as usize))
    }

pub const IntentBlockedLLMQuota: &str = "llm_quota_exhausted";
// var latest *TaskLLMProfile - package-level var, see Go source
// var exhaustedAt sql.NullTime - package-level var, see Go source
// var rowRevision int64 - package-level var, see Go source
// var exhaustedAt sql.NullTime - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var out []TaskSource - package-level var, see Go source
// var source TaskSource - package-level var, see Go source
// var out []TaskLLMProfile - package-level var, see Go source
// var entry TaskLLMProfile - package-level var, see Go source
// var lockedID int64 - package-level var, see Go source
// var active any - package-level var, see Go source
// var rotation any - package-level var, see Go source
// var out TaskLLMTransition - package-level var, see Go source
// var next int64 - package-level var, see Go source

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

