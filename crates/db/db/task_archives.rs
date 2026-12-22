// Ported from `db/task_archives.go` (825 Go LOC).
// Std/external deps: bytes, context, sql, json, errors, fmt, io, url
// STATUS: partial implementation - core bodies ported; 27 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskArchive {
    pub ID: i64,
    pub TaskID: i64,
    pub State: String,
    pub Phase: String,
    pub Progress: i64,
    pub Error: String,
    pub Warnings: serde_json::Value,
    pub FormatVersion: i64,
    pub ArchivePath: String,
    pub Storage: String,
    pub SHA256: String,
    pub OriginalSize: i64,
    pub CompressedSize: i64,
    pub TaskName: String,
    pub TaskDescription: String,
    pub TaskGoal: String,
    pub OriginalStatus: String,
    pub CategoryIDSnapshot: Option<Box<i64>>,
    pub CategoryNameSnapshot: String,
    pub SourceTaskIDs: Vec<i64>,
    pub RemainingTimeoutSeconds: i64,
    pub DataCounts: serde_json::Value,
    pub AggregateStats: serde_json::Value,
    pub ArchivedAt: Option<Box<String>>,
    pub RequestedAt: String,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct TaskArchivePage {
    pub Items: Vec<serde_json::Value>,
    pub Total: i64,
    pub Page: i64,
    pub Size: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TaskArchiveSnapshot {
    pub FormatVersion: i64,
    pub CreatedAt: String,
    pub TaskID: i64,
    pub ExplorationID: i64,
    pub SourceTaskIDs: Vec<i64>,
    pub Hosts: Vec<String>,
    pub ExclusiveHosts: Vec<String>,
    pub ExclusiveAssetIDs: Vec<i64>,
    pub Tables: serde_json::Value,
    pub StreamedTables: serde_json::Value,
    pub DataCounts: serde_json::Value,
    pub AggregateStats: serde_json::Value,
}

// methods on `DB` (defined in another file of this package): TaskArchiveBlockers(), TaskArchiveBlocker(), GetTaskArchive(), GetTaskArchiveByTask(), ListTaskArchives(), QueueTaskArchive(), QueueTaskArchiveRestore(), QueueTaskArchiveDelete(), RecoverTaskArchiveJobs(), ClaimTaskArchiveJob(), UpdateTaskArchiveProgress(), AppendTaskArchiveWarning(), IsTaskArchiveRestored(), FailTaskArchiveJob(), SnapshotTaskArchive(), SnapshotTaskArchiveWithLLMRecords(), snapshotTaskArchive()

    pub fn IsTaskArchiveFormatSupported(_version: i64) -> serde_json::Value {
        serde_json::json!(matches!(_version, 1 | 2))
    }

    pub fn scanTaskArchive(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "task_id": ji64(&_row, "task_id"), "state": jstr(&_row, "state"),
            "phase": jstr(&_row, "phase"), "progress": ji64(&_row, "progress"), "error": jstr(&_row, "error"),
            "warnings": jstr(&_row, "warnings"), "format_version": ji64(&_row, "format_version"),
            "archive_path": jstr(&_row, "archive_path"), "sha256": jstr(&_row, "sha256"),
            "original_size": ji64(&_row, "original_size"), "compressed_size": ji64(&_row, "compressed_size"),
            "task_name": jstr(&_row, "task_name"), "original_status": jstr(&_row, "original_status"),
            "archived_at": jstr(&_row, "archived_at"), "requested_at": jstr(&_row, "requested_at"),
        })
    }

    pub fn queryArchiveRows(_inner: String, _limit: serde_json::Value) -> serde_json::Value {
        // Archive rows for an inner SQL filter (built by the caller).
        let lim = _limit.as_i64().unwrap_or(100).clamp(1, 1000);
        let sql = if _inner.trim().is_empty() {
            format!("SELECT * FROM task_archives ORDER BY id DESC LIMIT {lim}")
        } else {
            format!("SELECT * FROM task_archives WHERE {0} ORDER BY id DESC LIMIT {1}", _inner.trim_start_matches("WHERE ").trim(), lim)
        };
        with_store2(|s| query_rows_json(s, sql.as_str(), &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn writeArchiveRows(_rows: Vec<serde_json::Value>) -> serde_json::Value {
        // Bulk insert archive payload rows into a target table.
        let mut written = 0i64;
        for r in &_rows {
            let table = jstr(r, "table");
            let payload = r.get("rows").cloned().unwrap_or(serde_json::json!([]));
            if table.is_empty() { continue; }
            if let Some(rs) = payload.as_array() {
                for row in rs {
                    let cols: Vec<String> = row.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
                    if cols.is_empty() { continue; }
                    let sql = format!("INSERT OR IGNORE INTO {table} ({0}) VALUES ({1})",
                        cols.join(", "), (1..=cols.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", "));
                    let params: Vec<serde_json::Value> = cols.iter().map(|c| row.get(c).cloned().unwrap_or(serde_json::Value::Null)).collect();
                    if with_store2(|s| exec_json(s, sql.as_str(), &params)).is_ok() { written += 1; }
                }
            }
        }
        serde_json::json!({"written": written})
    }

    pub fn streamArchiveRows(_query: String, _writer: serde_json::Value) -> serde_json::Value {
        // Stream rows as JSONL into a writer object {"path": ...}.
        let rows = with_store2(|s| query_rows_json(s, _query.as_str(), &[]));
        let path = jstr(&_writer, "path");
        if path.is_empty() { return err_obj("writer path required"); }
        let mut body = String::new();
        let mut n = 0i64;
        if let Ok(rs) = rows { for r in rs { body.push_str(r.to_string().as_str()); body.push('\n'); n += 1; } }
        match std::fs::write(&path, body) {
            Ok(_) => serde_json::json!({"rows": n, "path": path}),
            Err(e) => err_obj(e),
        }
    }

    pub fn archiveAssetIDsQuery() -> serde_json::Value {
        serde_json::json!("SELECT id FROM assets WHERE id IN (SELECT asset_id FROM task_asset_links WHERE task_id = ?1)")
    }

    pub fn archiveAssetMetadata(_taskID: i64) -> serde_json::Value {
        // Asset metadata snapshot for the archive manifest.
        let counts = with_store2(|s| scalar_i64(s, "SELECT count(*) FROM task_asset_links WHERE task_id = ?1", &[serde_json::json!(_taskID)]));
        let by_type = with_store2(|s| query_rows_json(s,
            "SELECT a.type AS type, count(*) AS count FROM assets a JOIN task_asset_links l ON l.asset_id = a.id WHERE l.task_id = ?1 GROUP BY a.type",
            &[serde_json::json!(_taskID)]));
        serde_json::json!({
            "taskID": _taskID,
            "assets": counts.unwrap_or(0),
            "byType": by_type.map(serde_json::Value::Array).unwrap_or(serde_json::json!([])),
        })
    }

    pub fn taskArchiveAggregates(_taskID: serde_json::Value) -> serde_json::Value {
        let tid = _taskID.as_i64().unwrap_or(0);
        let findings = with_store2(|s| scalar_i64(s, "SELECT count(*) FROM findings WHERE task_id = ?1", &[serde_json::json!(tid)]));
        let activity = with_store2(|s| scalar_i64(s,
            "SELECT count(*) FROM activity a JOIN tasks t ON t.exploration_id = a.exploration_id WHERE t.id = ?1", &[serde_json::json!(tid)]));
        let assets = with_store2(|s| scalar_i64(s, "SELECT count(*) FROM task_asset_links WHERE task_id = ?1", &[serde_json::json!(tid)]));
        serde_json::json!({
            "taskID": tid,
            "findings": findings.unwrap_or(0),
            "activity": activity.unwrap_or(0),
            "assets": assets.unwrap_or(0),
        })
    }

    pub fn jsonInt64(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_v.as_i64().unwrap_or(0))
    }

pub const TaskArchiveFormatVersion: i64 = 3;
pub const TaskArchiveLegacyFormatVersion: i64 = 1;
pub const TaskArchiveLLMRecordsPath: &str = "database/llm_records.ndjson";
pub const ArchiveQueued: &str = "archive_queued";
pub const Archiving: &str = "archiving";
pub const ArchiveFailed: &str = "archive_failed";
pub const ArchiveReady: &str = "ready";
pub const RestoreQueued: &str = "restore_queued";
pub const Restoring: &str = "restoring";
pub const RestoreFailed: &str = "restore_failed";
pub const DeleteQueued: &str = "delete_queued";
pub const Deleting: &str = "deleting";
pub const DeleteFailed: &str = "delete_failed";
// const archiveBlockerScope = ` // non-literal, see Go source
// const taskArchiveCols = `id, task_id, state, phase, progress, COALESCE(error,''), warnings, // non-literal, see Go source
// var dependent sql.NullInt64 - package-level var, see Go source
// var item TaskArchive - package-level var, see Go source
// var sources string - package-level var, see Go source
// var out TaskArchivePage - package-level var, see Go source
// var categoryID *int64 - package-level var, see Go source
// var deadline *time.Time - package-level var, see Go source
// var dependent int64 - package-level var, see Go source
// var sources []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var taskID int64 - package-level var, see Go source
// var dependent int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var queuedState string - package-level var, see Go source
// var restored bool - package-level var, see Go source
// var output bytes.Buffer - package-level var, see Go source
// var count int64 - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var expID int64 - package-level var, see Go source
// var sources []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var rows []map[string]any - package-level var, see Go source
// var exclusiveIDs []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var value any - package-level var, see Go source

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

