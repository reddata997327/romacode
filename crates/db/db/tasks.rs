// Ported from `db/tasks.go` (897 Go LOC).
// Std/external deps: sql, json, errors, fmt, strconv, time
// STATUS: partial implementation - core bodies ported; 17 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct Task {
    pub ID: i64,
    pub Name: serde_json::Value,
    pub CategoryID: Option<Box<i64>>,
    pub CategoryName: String,
    pub Pinned: bool,
    pub PinnedAt: Option<Box<String>>,
    pub Description: String,
    pub Goal: String,
    pub ExplorationID: i64,
    pub Status: String,
    pub Paused: bool,
    pub Queued: bool,
    pub QueuedAt: Option<Box<String>>,
    pub QueueMode: String,
    pub LLMProfileID: Option<Box<i64>>,
    pub LLMProfileIDs: Vec<i64>,
    pub ReadyLLMProfileIDs: Vec<i64>,
    pub ActiveLLMProfileID: Option<Box<i64>>,
    pub LLMChainRevision: i64,
    pub LLMFailoverState: String,
    pub LLMFailoverReason: String,
    pub LLMRotate: bool,
    pub SourceTaskIDs: Vec<i64>,
    pub CompanyIDs: Vec<i64>,
    pub ParentRef: serde_json::Value,
    pub CreatedAt: String,
    pub CompletedAt: Option<Box<serde_json::Value>>,
    pub TimeoutSeconds: serde_json::Value,
    pub FirstRunAt: Option<Box<serde_json::Value>>,
    pub DeadlineAt: Option<Box<serde_json::Value>>,
    pub PlanHeartbeatSeconds: i64,
    pub PlanQuietMode: bool,
    pub TargetGate: bool,
    pub CoverageEnabled: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TaskDeleteResult {
    pub AssetsDeleted: i64,
    pub AssetsDetached: i64,
    pub FindingsDeleted: i64,
    pub LLMRecordsDeleted: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskDeletePreparation {
    pub ExplorationID: i64,
    pub TrafficHosts: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskCreateOptions {
    pub Name: serde_json::Value,
    pub CategoryID: Option<Box<i64>>,
    pub SourceTaskIDs: Vec<i64>,
    pub CompanyIDs: Vec<i64>,
    pub LLMProfileIDs: Vec<i64>,
    pub TimeoutSeconds: i64,
    pub PlanHeartbeatSeconds: i64,
    pub PlanQuietMode: Option<Box<bool>>,
    pub CoverageEnabled: Option<Box<bool>>,
    pub InterceptRules: Vec<serde_json::Value>,
    pub LLMRotate: Option<Box<bool>>,
    pub TargetGate: Option<Box<bool>>,
    pub CompanyScopeByAgent: bool,
    pub CompanyScopeCallerID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskPatch {
    pub Name: Option<Box<String>>,
    pub Pinned: Option<Box<bool>>,
    pub PlanQuietMode: Option<Box<bool>>,
    pub TargetGate: Option<Box<bool>>,
    pub ChangedBy: String,
    pub ClientIP: String,
}

// methods on `DB` (defined in another file of this package): CreateTask(), CreateTaskWithOptions(), SetParentRef(), ListTasks(), UpdateTask(), GetTask(), SetPaused(), Enqueue(), Dequeue(), SetQueued(), SetStatus(), SetTerminalStatusGuarded(), ClearRunEndReason(), StampFirstRun(), DeleteTask(), DeleteTaskCascade(), DeleteTaskCascadePrepared(), ExtendTaskTimeout()

    pub fn IsTerminal(_status: String) -> serde_json::Value {
        serde_json::json!(matches!(_status.as_str(), "completed" | "failed" | "cancelled" | "archived" | "timeout"))
    }

    pub fn NormalizeTaskCompanyIDs(_ids: serde_json::Value) -> serde_json::Value {
        let mut ids: Vec<i64> = _ids.as_array()
            .map(|a| a.iter().filter_map(|v| v.as_i64()).filter(|i| *i > 0).collect())
            .unwrap_or_default();
        ids.sort();
        ids.dedup();
        serde_json::json!(ids)
    }

    pub fn normalizeHeartbeat(_sec: i64) -> serde_json::Value {
        // heartbeat 5..=600 seconds (0 = default).
        if _sec == 0 { return serde_json::json!(30); }
        serde_json::json!(_sec.clamp(5, 600))
    }

    pub fn insertTaskCompanies(_taskID: i64, _companyIDs: Vec<i64>, _approvedByOperator: bool, _callerTaskID: i64) -> serde_json::Value {
        // Link task->company scope; approved flag lands in task_scope rows.
        let now = crate::db::util::now_iso();
        let mut n = 0i64;
        for cid in &_companyIDs {
            let res = with_store2(|s| exec_json(s,
                "INSERT OR IGNORE INTO task_scope (task_id, kind, company_id, source, expanded, created_at) VALUES (?1, 'company', ?2, ?3, 0, ?4)",
                &[serde_json::json!(_taskID), serde_json::json!(cid),
                  serde_json::json!(if _approvedByOperator { "operator_approved" } else { "requested" }),
                  serde_json::json!(now.clone())]));
            if res.is_ok() { n += 1; }
        }
        let _ = _callerTaskID;
        serde_json::json!({"linked": n})
    }

    pub fn companiesInheritableByCallerTx(_companyIDs: Vec<i64>) -> serde_json::Value {
        // Companies inheritable by a caller: those with approved scope rows.
        let mut out = vec![];
        for cid in &_companyIDs {
            let ok = with_store2(|s| scalar_i64(s,
                "SELECT count(*) FROM company_scope WHERE company_id = ?1 AND approved_by_operator = 1",
                &[serde_json::json!(cid)]));
            if ok.unwrap_or(0) > 0 { out.push(serde_json::json!(cid)); }
        }
        serde_json::json!(out)
    }

    pub fn insertTaskRelations(_taskID: i64, _sourceIDs: Vec<i64>) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let mut n = 0i64;
        for sid in &_sourceIDs {
            if with_store2(|s| exec_json(s, "INSERT OR IGNORE INTO task_relations (task_id, source_task_id, created_at) VALUES (?1, ?2, ?3)",
                &[serde_json::json!(_taskID), serde_json::json!(sid), serde_json::json!(now.clone())])).is_ok() { n += 1; }
        }
        serde_json::json!({"inserted": n})
    }

    pub fn insertTaskLLMProfiles(_taskID: i64, _profileIDs: Vec<i64>) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let mut n = 0i64;
        for (i, pid) in _profileIDs.iter().enumerate() {
            if with_store2(|s| exec_json(s,
                "INSERT OR IGNORE INTO task_llm_profiles (task_id, profile_id, position, status, created_at, updated_at) VALUES (?1, ?2, ?3, 'active', ?4, ?4)",
                &[serde_json::json!(_taskID), serde_json::json!(pid), serde_json::json!(i as i64), serde_json::json!(now.clone())])).is_ok() { n += 1; }
        }
        serde_json::json!({"inserted": n})
    }

    pub fn scanTask(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "name": jstr(&_row, "name"), "description": jstr(&_row, "description"),
            "goal": jstr(&_row, "goal"), "exploration_id": ji64(&_row, "exploration_id"),
            "status": jstr(&_row, "status"), "paused": ji64(&_row, "paused") != 0,
            "queued": ji64(&_row, "queued") != 0, "queue_mode": jstr(&_row, "queue_mode"),
            "company_id": _row.get("company_id").cloned().unwrap_or(serde_json::Value::Null),
            "timeout_seconds": ji64(&_row, "timeout_seconds"),
            "coverage_enabled": ji64(&_row, "coverage_enabled") != 0,
            "created_at": jstr(&_row, "created_at"), "updated_at": jstr(&_row, "updated_at"),
        })
    }

    pub fn updateTask(_id: i64, _patch: serde_json::Value) -> serde_json::Value {
        // Apply a patch map to the tasks row (whitelisted columns).
        const UPDATABLE: &[&str] = &["name", "description", "goal", "status", "paused", "queued", "queue_mode", "timeout_seconds", "coverage_enabled"];
        let mut sets: Vec<String> = vec![];
        let mut args: Vec<serde_json::Value> = vec![];
        if let Some(o) = _patch.as_object() {
            let mut i = 1usize;
            for k in UPDATABLE {
                if let Some(v) = o.get(*k) {
                    sets.push(format!("{0} = ?{1}", k, i + 1));
                    args.push(v.clone());
                    i += 1;
                }
            }
        }
        if sets.is_empty() { return serde_json::json!({"updated": 0}); }
        sets.push(format!("updated_at = ?{}", args.len() + 2));
        args.push(serde_json::json!(crate::db::util::now_iso()));
        let sql = format!("UPDATE tasks SET {0} WHERE id = ?1", sets.join(", "));
        let mut all = vec![serde_json::json!(_id)];
        all.extend(args);
        with_store2(|s| exec_json(s, sql.as_str(), &all))
            .map(|c| serde_json::json!({"updated": c}))
            .unwrap_or_else(|e| err_obj(e))
    }

pub const MinPlanHeartbeatSeconds: i64 = 600;
pub const MaxTaskSourceCount: i64 = 8;
pub const MaxTaskCompanyCount: i64 = 32;
pub const taskCompanyAssetSource: &str = "company";
// const taskCols = `id, COALESCE(name,''), category_id, // non-literal, see Go source
// var ids []int64 - package-level var, see Go source
// var expID int64 - package-level var, see Go source
// var categoryName string - package-level var, see Go source
// var active *int64 - package-level var, see Go source
// var inherited []int64 - package-level var, see Go source
// var err error - package-level var, see Go source
// var inserted int - package-level var, see Go source
// var out []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var t Task - package-level var, see Go source
// var out []*Task - package-level var, see Go source
// var before bool - package-level var, see Go source
// var deadline *time.Time - package-level var, see Go source
// var expID int64 - package-level var, see Go source
// var timeoutSeconds int - package-level var, see Go source
// var deadline *time.Time - package-level var, see Go source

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

