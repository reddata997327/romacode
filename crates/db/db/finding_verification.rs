// Ported from `db/finding_verification.go` (50 Go LOC).
// Std/external deps: fmt
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

// methods on `DB` (defined in another file of this package): SetFindingVerification()

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
    pub fn ValidVerificationStatus(_s: String) -> serde_json::Value {
        serde_json::json!(matches!(_s.as_str(), "unverified" | "pending" | "verified" | "failed" | "not_reproducible"))
    }

pub const VerificationVerified: &str = "verified";
pub const VerificationUnverified: &str = "unverified";
pub const VerificationBlocked: &str = "blocked";
pub const VerificationNotAssessed: &str = "not_assessed";
pub const VerificationFalsePositive: &str = "false_positive";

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

