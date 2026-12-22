// Ported from `db/lessons.go` (576 Go LOC).
// Std/external deps: context, sha256, sql, hex, json, errors, fmt, strings
// STATUS: partial implementation - core bodies ported; 14 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct Lesson {
    pub ID: i64,
    pub Kind: serde_json::Value,
    pub Cue: String,
    pub Action: String,
    pub CategoryID: i64,
    pub CompanyID: i64,
    pub Status: String,
    pub Support: i64,
    pub Evidence: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct findingRow {
    pub findingID: i64,
    pub vulnclass: String,
    pub name: String,
    pub summary: String,
    pub severity: String,
    pub status: String,
    pub retestID: i64,
    pub verdict: String,
}

/// Go interface `sqlExecQuerier` ported as a data placeholder; method set:
///   ExecContext(ctx context.Context, query string, args ...any) (sql.Result, error)
///   QueryContext(ctx context.Context, query string, args ...any) (*sql.Rows, error)
///   QueryRowContext(ctx context.Context, query string, args ...any) *sql.Row
#[derive(Debug, Clone, Default)]
pub struct sqlExecQuerier { pub _iface: () }

// methods on `DB` (defined in another file of this package): ExtractLessonsForTask(), TaskLessons(), LogLessonUsage()

    pub fn lessonText(_s: String, _limit: i64) -> serde_json::Value {
        // One-line lesson text, truncated.
        let one = _s.lines().next().unwrap_or("").trim().to_string();
        let lim = _limit.max(16) as usize;
        serde_json::Value::String(trunc_chars(one.as_str(), lim))
    }

    pub fn lessonDedupeKey(_kind: String, _categoryID: i64, _cue: String) -> serde_json::Value {
        let cue: String = _cue.trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
        let cue = cue.trim_matches('_').to_string();
        serde_json::json!(format!("{}|{}|{}", _kind.to_lowercase(), _categoryID, cue))
    }

    pub fn taskCompanyIDsQ(_taskID: serde_json::Value) -> serde_json::Value {
        // Company ids a task is scoped to (task_scope company rows + task.company_id).
        let tid = _taskID.as_i64().unwrap_or(0);
        let mut ids: Vec<i64> = vec![];
        if let Ok(rows) = with_store2(|s| query_rows_json(s, "SELECT DISTINCT company_id AS id FROM task_scope WHERE task_id = ?1 AND company_id IS NOT NULL", &[serde_json::json!(tid)])) {
            for r in rows { if let Some(i) = r.get("id").and_then(|v| v.as_i64()) { ids.push(i); } }
        }
        if let Ok(Some(row)) = with_store2(|s| query_one_json(s, "SELECT company_id AS id FROM tasks WHERE id = ?1 AND company_id IS NOT NULL", &[serde_json::json!(tid)])) {
            if let Some(i) = row.get("id").and_then(|v| v.as_i64()) { ids.push(i); }
        }
        ids.sort();
        ids.dedup();
        serde_json::json!(ids)
    }

    pub fn taskLessonScopeQ(_taskID: serde_json::Value, _companyIDs: Vec<i64>) -> serde_json::Value {
        // Lesson visibility: task category/company match or global rows.
        let tid = _taskID.as_i64().unwrap_or(0);
        with_store2(|s| query_rows_json(s,
            "SELECT l.* FROM rsi_lessons l WHERE l.status = 'active' AND (l.company_id IS NULL OR l.company_id IN (SELECT company_id FROM task_scope WHERE task_id = ?1)) ORDER BY l.updated_at DESC LIMIT 50",
            &[serde_json::json!(tid)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn taskLessonScope(_d: serde_json::Value, _companyIDs: Vec<i64>) -> serde_json::Value {
        // Filter lesson rows by company ids when the row is company-bound.
        let cid = _d.get("company_id").and_then(|v| v.as_i64());
        match cid {
            None => serde_json::json!(true),
            Some(c) => serde_json::json!(_companyIDs.contains(&c)),
        }
    }

    pub fn lessonExtractCompanyID(_companyIDs: Vec<i64>) -> serde_json::Value {
        // Single-company lessons use the sole id; multi-company stay global.
        if _companyIDs.len() == 1 { serde_json::json!(_companyIDs[0]) } else { serde_json::Value::Null }
    }

    pub fn ExtractLessonsForTaskTx(_taskID: i64, _findings: serde_json::Value) -> serde_json::Value {
        // Extract lessons from finding rows for a task.
        let mut created = 0i64;
        for f in jarr(&_findings, "findings").clone() {
            let kind = format!("finding:{}", jstr(&f, "vulnclass"));
            let cue = lessonText(jstr(&f, "summary"), 120).as_str().unwrap_or("").to_string();
            let key = lessonDedupeKey(kind.clone(), 0, cue.clone()).as_str().unwrap_or("").to_string();
            let action = jstr(&f, "evidence");
            let res = with_store2(|s| exec_json(s,
                "INSERT INTO rsi_lessons (dedupe_key, kind, cue, action, status, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?5) ON CONFLICT(dedupe_key) DO UPDATE SET updated_at = excluded.updated_at",
                &[serde_json::json!(key), serde_json::json!(kind.clone()), serde_json::json!(cue.clone()),
                  serde_json::json!(action.clone()), serde_json::json!(crate::db::util::now_iso())]));
            if res.is_ok() {
                created += 1;
                let _ = with_store2(|s| exec_json(s,
                    "INSERT INTO rsi_lesson_evidence (lesson_id, source_kind, source_id, detail, withdrawn_at) SELECT id, 'finding', ?2, ?3, NULL FROM rsi_lessons WHERE dedupe_key = ?1",
                    &[serde_json::json!(key.clone()), serde_json::json!(ji64(&f, "id")), serde_json::json!(action.clone())]));
            }
        }
        serde_json::json!({"created": created})
    }

    pub fn extractLessonsForTaskQ(_taskID: serde_json::Value, _findings: serde_json::Value) -> serde_json::Value {
        ExtractLessonsForTaskTx(_taskID.as_i64().unwrap_or(0), _findings.clone())
    }

    pub fn upsertLessonQ(_key: String, _kind: String, _cue: String, _categoryID: serde_json::Value) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let res = with_store2(|s| exec_json(s,
            "INSERT INTO rsi_lessons (dedupe_key, kind, cue, action, category_id, status, created_at, updated_at) VALUES (?1, ?2, ?3, '', ?4, 'active', ?5, ?5) ON CONFLICT(dedupe_key) DO UPDATE SET cue = excluded.cue, category_id = excluded.category_id, updated_at = excluded.updated_at",
            &[serde_json::json!(_key.clone()), serde_json::json!(_kind.clone()), serde_json::json!(_cue.clone()),
              _categoryID.clone(), serde_json::json!(now.clone())]));
        res.map(|_| with_store2(|s| query_one_json(s, "SELECT * FROM rsi_lessons WHERE dedupe_key = ?1", &[serde_json::json!(_key)]))
                .map(|v| v.unwrap_or(serde_json::Value::Null)).unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }

    pub fn retractLessonEvidenceQ(_sourceKind: String, _sourceID: i64, _fromKind: String) -> serde_json::Value {
        // Withdraw evidence rows; retire lessons left with none.
        let now = crate::db::util::now_iso();
        let _ = with_store2(|s| exec_json(s,
            "UPDATE rsi_lesson_evidence SET withdrawn_at = ?3 WHERE source_kind = ?1 AND source_id = ?2 AND withdrawn_at IS NULL",
            &[serde_json::json!(_sourceKind.clone()), serde_json::json!(_sourceID), serde_json::json!(now.clone())]));
        retireLessonsIfEmpty(vec![])
    }

    pub fn retractFindingRetestEvidenceQ(_findingID: i64, _fromKind: String) -> serde_json::Value {
        retractLessonEvidence("finding_retest".to_string(), _findingID, _fromKind)
    }

    pub fn collectLessonIDs(_lessons: serde_json::Value) -> serde_json::Value {
        let ids: Vec<i64> = jarr(&_lessons, "lessons").iter()
            .filter_map(|l| l.get("id").and_then(|v| v.as_i64()))
            .collect();
        serde_json::json!(ids)
    }

    pub fn retireLessonsIfEmptyQ(_ids: Vec<i64>) -> serde_json::Value {
        retireLessonsIfEmpty(_ids)
    }

    pub fn syncLessonsForFindingTx(_findingID: i64) -> serde_json::Value {
        // Re-extract lessons for one finding, then retire empty ones.
        let findings = with_store2(|s| query_rows_json(s, "SELECT * FROM findings WHERE id = ?1", &[serde_json::json!(_findingID)]));
        let payload = serde_json::json!({"findings": findings.unwrap_or_default()});
        ExtractLessonsForTaskTx(0, payload)
    }

    pub fn syncLessonsForFindingsTx(_findingIDs: Vec<i64>) -> serde_json::Value {
        let mut out = serde_json::json!({"created": 0});
        for fid in &_findingIDs {
            let r = syncLessonsForFinding(*fid);
            if let Some(n) = r.get("created").and_then(|v| v.as_i64()) {
                let cur = out.get("created").and_then(|v| v.as_i64()).unwrap_or(0);
                out.as_object_mut().map(|o| o.insert("created".into(), serde_json::json!(cur + n)));
            }
        }
        out
    }

    pub fn RenderLessons(_lessons: Vec<serde_json::Value>, _header: String, _renderedIDs: Vec<i64>) -> serde_json::Value {
        // Render the lessons block injected into worker prompts.
        if _lessons.is_empty() { return serde_json::Value::String(String::new()); }
        let mut md = String::new();
        md.push_str(if _header.is_empty() { "## Lessons" } else { _header.as_str() });
        md.push_str("\n");
        for l in &_lessons {
            let cue = jstr(l, "cue");
            let action = jstr(l, "action");
            if cue.is_empty() { continue; }
            md.push_str(&format!("- Cue: {cue}\n"));
            if !action.is_empty() { md.push_str(&format!("  Action: {action}\n")); }
        }
        let _ = _renderedIDs;
        serde_json::Value::String(md)
    }

pub const lessonCueMax: i64 = 160;
pub const lessonActionMax: i64 = 320;
pub const lessonDetailMax: i64 = 200;
// var lessonSyncTxTestHook func(ctx - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var cat sql.NullInt64 - package-level var, see Go source
// var findings []findingRow - package-level var, see Go source
// var fr findingRow - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ids []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var l Lesson - package-level var, see Go source
// var evidence []byte - package-level var, see Go source
// var taskID sql.NullInt64 - package-level var, see Go source
// var taskID sql.NullInt64 - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source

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

