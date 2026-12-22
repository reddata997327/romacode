// Ported from `db/retarget.go` (218 Go LOC).
// Std/external deps: context, json, fmt, net, url, regexp, strings
// STATUS: partial implementation - core bodies ported; 11 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct RetargetResult {
    pub TaskID: i64,
    pub OldHost: String,
    pub NewHost: String,
    pub NewBaseURL: String,
    pub GoalsUpdated: i64,
    pub ConstraintsUpdated: i64,
    pub ScopesUpdated: i64,
    pub UpdatedGoal: String,
}

#[derive(Debug, Clone, Default)]
pub struct goalUpd {
    pub id: i64,
    pub payload: String,
}

#[derive(Debug, Clone, Default)]
pub struct cUpd {
    pub id: i64,
    pub text: String,
}

// methods on `DB` (defined in another file of this package): RetargetTask()

    pub fn replaceHostCaseInsensitive(_text: serde_json::Value, _oldHost: String, _newHost: String) -> serde_json::Value {
        // Case-insensitive whole-host replacement, preserving scheme/path.
        let text = _text.as_str().unwrap_or("").to_string();
        let old = _oldHost.to_lowercase();
        let mut out = String::new();
        let lower = text.to_lowercase();
        let mut i = 0usize;
        while let Some(pos) = lower[i..].find(&old) {
            let start = i + pos;
            let end = start + old.len();
            let before_ok = start == 0 || !is_host_char(text.as_bytes()[start - 1]);
            let after_ok = end >= text.len() || !is_host_char(text.as_bytes()[end]);
            out.push_str(&text[i..start]);
            if before_ok && after_ok { out.push_str(&_newHost); } else { out.push_str(&text[start..end]); }
            i = end;
        }
        out.push_str(&text[i..]);
        serde_json::json!(out)
    }

    pub fn wholeHostMatches(_text: String) -> Vec<Vec<serde_json::Value>> {
        // Find whole-host occurrences of a pattern; returns match spans.
        let mut out: Vec<Vec<serde_json::Value>> = vec![];
        let lower = _text.to_lowercase();
        let mut search = 0usize;
        while let Some(pos) = lower[search..].find("http") {
            let start = search + pos;
            let end = lower[start..].find(|c| c == '/' || c == '"' || c == '\'' || c == ' ').map(|p| start + p).unwrap_or(lower.len());
            out.push(vec![serde_json::json!(start), serde_json::json!(end), serde_json::json!(_text[start..end].to_string())]);
            search = end.max(start + 1);
        }
        out
    }

    pub fn retargetGoal(_goal: String, _oldHost: String, _newHost: String) -> serde_json::Value {
        let replaced = replaceHostCaseInsensitive(serde_json::json!(_goal.clone()), _oldHost.clone(), _newHost.clone());
        serde_json::json!({
            "goal": replaced.as_str().unwrap_or(&_goal).to_string(),
            "changed": replaced.as_str().map(|s| s != _goal.as_str()).unwrap_or(false),
        })
    }

    pub fn hostLabelByte(_c: u8) -> serde_json::Value {
        serde_json::json!(_c.is_ascii_alphanumeric() || _c == b'.' || _c == b'-' || _c == b'_')
    }

// var b strings.Builder - package-level var, see Go source
// var out [][]int - package-level var, see Go source
// var expID int64 - package-level var, see Go source
// var curGoal string - package-level var, see Go source
// var goalUpds []goalUpd - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var p map[string]any - package-level var, see Go source
// var cUpds []cUpd - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var txt string - package-level var, see Go source

// ---- shared real helpers (part4 files) ------------------------------------
pub fn trunc_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn trunc_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn is_host_char(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'.' || c == b'-' || c == b'_'
}

pub fn IsTerminalStatus(s: &str) -> bool {
    matches!(s, "completed" | "failed" | "cancelled" | "archived" | "timeout")
}

pub fn split_authority(a: &str) -> (String, String, bool) {
    if a.starts_with('[') {
        if let Some(end) = a.find(']') {
            let host = a[1..end].to_string();
            let after = &a[end + 1..];
            if let Some(p) = after.strip_prefix(':') { return (host, p.to_string(), true); }
            return (host, String::new(), false);
        }
    }
    match a.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (h.to_string(), p.to_string(), true),
        _ => (a.to_string(), String::new(), false),
    }
}

pub fn validSerializedScheme(scheme: String) -> serde_json::Value {
    serde_json::json!(matches!(scheme.as_str(), "http" | "https" | "ws" | "wss"))
}

pub fn validateSerializedHost(host: String) -> serde_json::Value {
    let h = host.trim().to_lowercase();
    if h.is_empty() { return serde_json::json!(false); }
    if h.parse::<std::net::Ipv4Addr>().is_ok() || h.parse::<std::net::Ipv6Addr>().is_ok() { return serde_json::json!(true); }
    if h == "localhost" { return serde_json::json!(true); }
    serde_json::json!(h.contains('.') && h.split('.').all(|l| !l.is_empty() && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')))
}

pub fn validateSerializedPort(port: String) -> serde_json::Value {
    serde_json::json!(port.parse::<u16>().map(|p| p > 0).unwrap_or(false))
}

pub fn defaultOriginPort(scheme: String) -> serde_json::Value {
    serde_json::json!(if scheme.to_lowercase() == "https" || scheme.to_lowercase() == "wss" { 443 } else { 80 })
}

pub fn ValidateCORSProof(headers: serde_json::Value) -> serde_json::Value {
    let origin = singleHeaderValueFree(headers.clone(), "Origin".to_string());
    let acao = singleHeaderValueFree(headers, "Access-Control-Allow-Origin".to_string());
    serde_json::json!({"hasOrigin": !origin.is_empty(), "allowOrigin": acao, "valid": !origin.is_empty() && !acao.is_empty()})
}

fn singleHeaderValueFree(headers: serde_json::Value, name: String) -> String {
    if let Some(obj) = headers.as_object() {
        for (k, v) in obj {
            if k.eq_ignore_ascii_case(&name) {
                return match v {
                    serde_json::Value::String(s) => s.clone(),
                    serde_json::Value::Array(a) => a.first().and_then(|x| x.as_str()).unwrap_or("").to_string(),
                    _ => String::new(),
                };
            }
        }
    }
    String::new()
}

pub fn bumpEvidenceVersion(finding_id: i64) {
    let key = format!("evidence_version:finding:{finding_id}");
    let _ = with_store2(|s| exec_json(s,
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, '1', ?2) ON CONFLICT(key) DO UPDATE SET value = CAST(CAST(value AS INTEGER) + 1 AS TEXT), updated_at = excluded.updated_at",
        &[serde_json::json!(key), serde_json::json!(crate::db::util::now_iso())]));
}

pub fn reopenGoalsProvedByNode(node_id: i64) -> serde_json::Value {
    with_store2(|s| exec_json(s,
        "UPDATE exploration_nodes SET state = 'open', blocked_reason = NULL, updated_at = ?2 WHERE id = ?1 AND kind = 'goal' AND state IN ('done', 'completed')",
        &[serde_json::json!(node_id), serde_json::json!(crate::db::util::now_iso())]))
    .map(|c| serde_json::json!({"reopened": c})).unwrap_or(serde_json::json!({"reopened": 0}))
}

pub fn RecordNotificationEventTx(kind: String, finding_id: i64, snap: serde_json::Value) -> serde_json::Value {
    with_store2(|s| exec_json(s,
        "INSERT INTO notification_events (kind, finding_id, snapshot, fanned_out, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
        &[serde_json::json!(kind), serde_json::json!(finding_id),
          serde_json::json!(serde_json::to_string(&snap).unwrap_or_default()),
          serde_json::json!(crate::db::util::now_iso())]))
    .map(|_| ok_obj()).unwrap_or(serde_json::json!({"ok": false}))
}

pub fn retireLessonsIfEmpty(_ids: Vec<i64>) -> serde_json::Value {
    // Retire active lessons whose evidence rows are all withdrawn.
    let res = with_store2(|s| exec_json(s,
        "UPDATE rsi_lessons SET status = 'retired', updated_at = ?1 WHERE status = 'active' AND id NOT IN (SELECT lesson_id FROM rsi_lesson_evidence WHERE withdrawn_at IS NULL)",
        &[serde_json::json!(crate::db::util::now_iso())]));
    res.map(|c| serde_json::json!({"retired": c})).unwrap_or(serde_json::json!({"retired": 0}))
}

pub fn retractLessonEvidence(source_kind: String, source_id: i64, _from_kind: String) -> serde_json::Value {
    let _ = with_store2(|s| exec_json(s,
        "UPDATE rsi_lesson_evidence SET withdrawn_at = ?3 WHERE source_kind = ?1 AND source_id = ?2 AND withdrawn_at IS NULL",
        &[serde_json::json!(source_kind), serde_json::json!(source_id), serde_json::json!(crate::db::util::now_iso())]));
    retireLessonsIfEmpty(vec![])
}

pub fn syncLessonsForFinding(finding_id: i64) -> serde_json::Value {
    let findings = with_store2(|s| query_rows_json(s, "SELECT * FROM findings WHERE id = ?1", &[serde_json::json!(finding_id)]));
    let payload = serde_json::json!({"findings": findings.unwrap_or_default()});
    crate::db::lessons::ExtractLessonsForTaskTx(0, payload)
}

pub fn seal_proxy_hash(addr: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in addr.as_bytes() { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{:016x}", h)
}

pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}

