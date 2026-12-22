// Ported from `db/task_credentials.go` (132 Go LOC).
// Std/external deps: errors, strings, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskCredential {
    pub ID: i64,
    pub TaskID: i64,
    pub Domain: String,
    pub Username: String,
    pub Password: String,
    pub Source: serde_json::Value,
    pub Note: String,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct TaskCredentialInput {
    pub Domain: String,
    pub Username: String,
    pub Password: String,
    pub Source: String,
    pub Note: String,
}

impl TaskCredentialInput {
    pub fn normalize(_c: serde_json::Value) -> serde_json::Value {
        // Trim + lowercase domain, keep username/password verbatim.
        serde_json::json!({
            "domain": jstr(&_c, "domain").trim().to_lowercase(),
            "username": jstr(&_c, "username"),
            "password": jstr(&_c, "password"),
            "source": if jstr(&_c, "source").is_empty() { "agent".to_string() } else { jstr(&_c, "source") },
            "note": jstr(&_c, "note"),
        })
    }
}

// methods on `DB` (defined in another file of this package): UpsertTaskCredential(), TaskCredentials(), DeleteTaskCredential()

// methods on `ExplorationStore` (defined in another file of this package): UpsertTaskCredential(), TaskCredentials()

// var ErrTaskCredentialInvalid = - package-level var, see Go source
// var c TaskCredential - package-level var, see Go source
// var out []TaskCredential - package-level var, see Go source
// var c TaskCredential - package-level var, see Go source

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

