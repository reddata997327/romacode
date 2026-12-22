// Ported from `db/task_intercept.go` (122 Go LOC).
// Std/external deps: sql, fmt
// STATUS: partial implementation - core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskInterceptRuleInput {
    pub Enabled: bool,
    pub Action: String,
    pub Kind: String,
    pub Pattern: String,
    pub Note: String,
}

// methods on `AssetStore` (defined in another file of this package): ListTaskInterceptRules(), TaskInterceptRulesSplit(), CreateTaskInterceptRule(), UpdateTaskInterceptRule(), DeleteTaskInterceptRule(), ToggleTaskInterceptRule()

    pub fn scanTaskInterceptRule(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "task_id": ji64(&_row, "task_id"),
            "enabled": ji64(&_row, "enabled") != 0, "action": jstr(&_row, "action"),
            "kind": jstr(&_row, "kind"), "pattern": jstr(&_row, "pattern"),
            "note": jstr(&_row, "note"),
        })
    }

    pub fn normalizeRuleAction(_action: String) -> serde_json::Value {
        match _action.to_lowercase().as_str() {
            "block" | "deny" => serde_json::json!("block"),
            "allow" | "pass" => serde_json::json!("allow"),
            "ask" | "review" | "pending" => serde_json::json!("ask"),
            _ => serde_json::json!("ask"),
        }
    }

    pub fn insertTaskInterceptRules(_tx: Option<Box<serde_json::Value>>, _taskID: i64, _rules: Vec<serde_json::Value>) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let mut inserted = 0i64;
        for r in &_rules {
            let res = with_store2(|s| exec_json(s,
                "INSERT INTO task_intercept_rules (task_id, enabled, action, kind, pattern, note, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
                &[serde_json::json!(_taskID), serde_json::json!(if r.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true) {1} else {0}),
                  r.get("action").cloned().unwrap_or(serde_json::json!("ask")), r.get("kind").cloned().unwrap_or(serde_json::Value::Null),
                  r.get("pattern").cloned().unwrap_or(serde_json::Value::Null), r.get("note").cloned().unwrap_or(serde_json::json!("")),
                  serde_json::json!(now.clone())]));
            if res.is_ok() { inserted += 1; }
        }
        serde_json::json!({"inserted": inserted})
    }

// const taskInterceptRuleCols = `id, enabled, action, kind, pattern, note, created_at, updated_at` // non-literal, see Go source
// var r AssetInterceptRule - package-level var, see Go source
// var out []AssetInterceptRule - package-level var, see Go source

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


pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}
