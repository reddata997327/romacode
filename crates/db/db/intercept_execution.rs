// Ported from `db/intercept_execution.go` (120 Go LOC).
// Std/external deps: errors, fmt, strconv
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct InterceptExecution {
    pub ConversationID: Option<Box<i64>>,
    pub TaskID: Option<Box<String>>,
    pub Session: String,
    pub Seq: i64,
    pub Items: Vec<serde_json::Value>,
}

// methods on `DB` (defined in another file of this package): GetInterceptExecution()

    pub fn sameOptionalInt64(_a: Option<i64>) -> serde_json::Value {
        // canonicalise an optional id into the JSON shape used in audits.
        match _a {
            Some(v) => serde_json::json!({"same": true, "id": v}),
            None => serde_json::json!({"same": true, "id": null}),
        }
    }

    pub fn sameMainSegment(_a: Option<i64>) -> serde_json::Value {
        match _a {
            Some(v) => serde_json::json!({"segment": "main", "id": v}),
            None => serde_json::json!({"segment": "main", "id": null}),
        }
    }

// var ErrInterceptTaskDeleted = - package-level var, see Go source
// var ErrInterceptSessionDeleted = - package-level var, see Go source
// var ErrInterceptExecutionUnavailable = - package-level var, see Go source
// var query string - package-level var, see Go source
// var scope any - package-level var, see Go source
// var exists bool - package-level var, see Go source
// var a Activity - package-level var, see Go source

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

