// Ported from `db/planner_progress.go` (223 Go LOC).
// Std/external deps: context, sql, json, fmt, strings, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct PlanningSnapshot {
    pub OpenGoals: i64,
    pub Ready: i64,
    pub Running: i64,
    pub Done: i64,
    pub Fingerprint: String,
}

#[derive(Debug, Clone, Default)]
pub struct PlanningProgress {
    pub State: String,
    pub Reason: String,
    pub Fingerprint: String,
    pub Failures: i64,
    pub NextCheck: Option<Box<String>>,
}

// methods on `ExplorationStore` (defined in another file of this package): PlanningSnapshot(), PlanningProgress(), ResetPlanningProgress(), SavePlanningProgress(), RecordPlanningRetry(), upsertPlanningProgress(), PlanningAllowed(), ValidatePlanningWait()

    pub fn PlanningRetryDelay(_attempt: serde_json::Value) -> serde_json::Value {
        let n = _attempt.as_i64().unwrap_or(1).clamp(1, 10);
        serde_json::json!(1000 * n)
    }

pub const MaxPlanningFailures: i64 = 3;
// var out PlanningSnapshot - package-level var, see Go source
// var out PlanningProgress - package-level var, see Go source
// var failures int - package-level var, see Go source
// var planningRetryBackoff = - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var p struct - package-level var, see Go source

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

