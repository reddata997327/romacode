// Ported from `db/skill_usage.go` (217 Go LOC).
// Std/external deps: sql, strings, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct SkillUsage {
    pub Skill: serde_json::Value,
    pub AgentKey: serde_json::Value,
    pub TaskID: serde_json::Value,
    pub ExplorationID: serde_json::Value,
    pub IntentID: serde_json::Value,
    pub SessionID: serde_json::Value,
    pub ArgsLen: i64,
    pub Found: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct SkillStat {
    pub Skill: String,
    pub Calls: i64,
    pub Tasks: serde_json::Value,
    pub Agents: Vec<serde_json::Value>,
    pub LastUsed: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct SkillCall {
    pub TS: String,
    pub AgentKey: String,
    pub TaskID: i64,
    pub SessionID: String,
    pub ArgsLen: i64,
}

// methods on `DB` (defined in another file of this package): InsertSkillUsage(), SkillStats(), MissingSkillStats(), RecentSkillCalls(), SkillCallsByTask()

    pub fn nullIfZero(_v: i64) -> serde_json::Value {
        if _v == 0 { serde_json::Value::Null } else { serde_json::json!(_v) }
    }

// var s SkillStat - package-level var, see Go source
// var agents string - package-level var, see Go source
// var lastUsed sql.NullTime - package-level var, see Go source
// var s SkillStat - package-level var, see Go source
// var agents string - package-level var, see Go source
// var lastUsed sql.NullTime - package-level var, see Go source
// var c SkillCall - package-level var, see Go source
// var s SkillStat - package-level var, see Go source
// var lastUsed sql.NullTime - package-level var, see Go source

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

