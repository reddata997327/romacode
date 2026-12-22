// Ported from `db/task_categories.go` (282 Go LOC).
// Std/external deps: sql, errors, fmt, strings, time, utf8, pgconn
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskCategory {
    pub ID: i64,
    pub Name: String,
    pub NKey: String,
    pub TaskCount: i64,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

// methods on `DB` (defined in another file of this package): CreateTaskCategory(), ListTaskCategories(), GetTaskCategory(), RenameTaskCategory(), DeleteTaskCategory(), SetTaskCategory(), SetTasksCategory()

    pub fn scanTaskCategory(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"id": ji64(&_row, "id"), "name": jstr(&_row, "name"), "nkey": jstr(&_row, "nkey")})
    }

    pub fn normalizeTaskCategoryName(_name: serde_json::Value) -> serde_json::Value {
        let n = _name.as_str().unwrap_or("").trim().to_lowercase();
        serde_json::json!(if n.is_empty() { "general".to_string() } else { n })
    }

    pub fn taskCategoryUniqueViolation(_err: crate::RomaError) -> serde_json::Value {
        serde_json::json!({"unique_violation": _err.to_string().contains("UNIQUE")})
    }

pub const MaxTaskCategoryNameRunes: i64 = 80;
pub const MaxTaskCategoryBatchSize: i64 = 100;
// const taskCategoryCols = `category.id, category.name, category.nkey, // non-literal, see Go source
// var category TaskCategory - package-level var, see Go source
// var pgErr *pgconn.PgError - package-level var, see Go source
// var taskExists bool - package-level var, see Go source
// var exists bool - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var category *TaskCategory - package-level var, see Go source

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

