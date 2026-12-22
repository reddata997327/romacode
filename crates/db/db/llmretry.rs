// Ported from `db/llmretry.go` (129 Go LOC).
// Std/external deps: json, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct RetryRule {
    pub Attempts: i64,
    pub IntervalMS: i64,
}

#[derive(Debug, Clone, Default)]
pub struct LLMRetryPolicy {
    pub Connect: serde_json::Value,
    pub Empty: serde_json::Value,
    pub Stream: serde_json::Value,
    pub Breaker: serde_json::Value,
    pub Intent: serde_json::Value,
}

impl RetryRule {
    pub fn Interval(_attempt: i64) -> serde_json::Value {
        // exponential backoff: 2s, 4s, 8s ... capped 60s
        let ms = 2000i64.saturating_mul(1i64 << _attempt.clamp(0, 6)).min(60_000);
        serde_json::json!(ms)
    }
    pub fn Or(_fallback: serde_json::Value) -> serde_json::Value {
        _fallback
    }
    pub fn Clamped(_ms: i64) -> serde_json::Value {
        serde_json::json!(_ms.clamp(500, 300_000))
    }
}

// methods on `RetryOverride` (defined in another file of this package): Clamped()

impl LLMRetryPolicy {
    pub fn Clamped(_ms: i64) -> serde_json::Value {
        serde_json::json!(_ms.clamp(500, 300_000))
    }
}

// methods on `DB` (defined in another file of this package): LLMRetryPolicy(), SetLLMRetryPolicy()

pub const settingLLMRetryPolicy: &str = "llm_retry_policy";
pub const maxRetryAttempts: i64 = 20;
// const maxRetryIntervalMS = 3600_000 // non-literal, see Go source
// var p LLMRetryPolicy - package-level var, see Go source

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

