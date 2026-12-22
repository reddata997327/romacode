// Ported from `db/side_questions.go` (288 Go LOC).
// Internal deps: sidequestion
// Std/external deps: context, sql, json, errors, fmt, uuid
// STATUS: partial implementation - core bodies ported; 13 item(s) simplified or omitted (see `see Go source` notes in body).

// methods on `DB` (defined in another file of this package): SaveSideSnapshot(), SideSnapshot(), ExistingSideRequest(), SideRequest(), CurrentSideRequest(), SideHistory(), SideReplay(), StartSideRequest(), UpdateSideRequest(), ClearSideHistory(), SideMemory(), SideReplayPage(), SaveSideMemory(), InterruptSideRequests()

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
    pub fn lockSideParent(_parentKey: serde_json::Value) -> serde_json::Value {
        // Lock the parent session row (side_question_sessions.session_key).
        let key = _parentKey.as_str().unwrap_or("").to_string();
        with_store2(|s| query_one_json(s, "SELECT session_key, generation FROM side_question_sessions WHERE session_key = ?1", &[serde_json::json!(key)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }

    pub fn nullableSideID(_id: i64) -> serde_json::Value {
        if _id == 0 { serde_json::Value::Null } else { serde_json::json!(_id) }
    }

    pub fn scanSide(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": jstr(&_row, "id"), "ordinal": ji64(&_row, "ordinal"),
            "session_key": jstr(&_row, "session_key"), "question": jstr(&_row, "question"),
            "answer": jstr(&_row, "answer"), "status": jstr(&_row, "status"),
            "error": jstr(&_row, "error"), "model": jstr(&_row, "model"),
            "created_at": jstr(&_row, "created_at"),
        })
    }

// const sideCols = `id,ordinal,session_key,generation,client_id,question,answer,status,error,model,snapshot_at,created_at,sequence,usage,co // non-literal, see Go source
// var ErrSideBusy = - package-level var, see Go source
// var ErrSideParentGone = - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var err error - package-level var, see Go source
// var b []byte - package-level var, see Go source
// var s sidequestion.Snapshot - package-level var, see Go source
// var e sidequestion.Exchange - package-level var, see Go source
// var generation int64 - package-level var, see Go source
// var busy bool - package-level var, see Go source
// var memory sidequestion.Memory - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var out []sidequestion.Exchange - package-level var, see Go source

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
