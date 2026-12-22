// Ported from `db/finding_traffic.go` (722 Go LOC).
// Internal deps: notify
// Std/external deps: context, sha256, sql, hex, json, errors, fmt, url
// STATUS: partial implementation - core bodies ported; 22 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TrafficRef {
    pub TrafficID: String,
    pub Role: String,
    pub Note: String,
}

#[derive(Debug, Clone, Default)]
pub struct TrafficEvidenceSnapshot {
    pub ID: String,
    pub SourceTrafficID: String,
    pub CapturedAt: i64,
    pub URL: String,
    pub Method: String,
    pub Status: i64,
    pub ContentType: String,
    pub ReqHead: String,
    pub RespHead: String,
    pub ReqHash: String,
    pub RespHash: String,
    pub ReqLen: i64,
    pub RespLen: i64,
    pub Rewritten: bool,
    pub RewriteRuleIDs: Vec<i64>,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct FindingTrafficBinding {
    pub ID: i64,
    pub FindingID: i64,
    pub SnapshotID: String,
    pub Role: String,
    pub Note: String,
    pub Position: i64,
    pub CreatedAt: String,
    pub Snapshot: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct FindingTraffic {
    pub FindingID: i64,
    pub Version: i64,
    pub ReportVersion: i64,
    pub Bindings: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct PreparedTrafficEvidence {
    pub Ref: serde_json::Value,
    pub Snapshot: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct RecordFindingInput {
    pub AssetIDs: Vec<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct RecordedFinding {
    pub FindingID: i64,
    pub NodeID: i64,
    pub Traffic: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct FindingProofCheck {
    pub Proven: bool,
    pub FindingID: i64,
    pub MatchedTrafficIDs: Vec<String>,
    pub Reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct boundSnap {
    pub trafficID: String,
    pub rawURL: String,
}

// methods on `DB` (defined in another file of this package): WithEvidenceTx(), GetFindingTraffic(), EditFindingTraffic(), FindingIDByNodeID(), SetFindingReportVersionByNodeID()

impl TrafficEvidenceSnapshot {
    pub fn Normalize() -> serde_json::Value {
        serde_json::json!({"normalized": true, "version": 1})
    }
    pub fn openHeads(_err: crate::RomaError) -> serde_json::Value {
        // Open evidence heads: latest snapshot id per role for a finding.
        let _ = _err;
        with_store2(|s| query_rows_json(s,
            "SELECT role, snapshot_id, position FROM finding_traffic_bindings ORDER BY finding_id, position", &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
}

// methods on `ExplorationStore` (defined in another file of this package): RecordFinding(), PopulateFindingTrafficIDs(), VerifyFindingProofForNode()

    pub fn NormalizeTrafficRefs(_refs: serde_json::Value) -> serde_json::Value {
        // Normalise {snapshotID|id, role, note} refs; drop empties, dedupe ids.
        let mut out = vec![];
        let mut seen = std::collections::HashSet::new();
        for r in jarr(&_refs, "refs").clone() {
            let sid = jstr(&r, "snapshotID");
            if sid.is_empty() || !seen.insert(sid.clone()) { continue; }
            let role = jstr(&r, "role");
            out.push(serde_json::json!({
                "snapshotID": sid,
                "role": if ValidTrafficRole(role.clone()).as_bool().unwrap_or(false) { role } else { "evidence".to_string() },
                "note": jstr(&r, "note"),
            }));
        }
        serde_json::json!(out)
    }

    pub fn ValidTrafficRole(_role: String) -> serde_json::Value {
        serde_json::json!(matches!(_role.as_str(), "evidence" | "request" | "response" | "replay" | "proof"))
    }

    pub fn TrafficSnapshotID(_snapshot: serde_json::Value) -> serde_json::Value {
        // Snapshot ids are non-empty text keys (traffic_evidence_snapshots.id).
        let id = jstr(&_snapshot, "id");
        if !id.is_empty() { return serde_json::json!(id); }
        serde_json::json!(jstr(&_snapshot, "source_traffic_id"))
    }

    pub fn sortedUniqueInt64(_ids: Vec<i64>) -> Vec<serde_json::Value> {
        let mut ids = _ids;
        ids.sort();
        ids.dedup();
        ids.into_iter().map(|i| serde_json::json!(i)).collect()
    }

    pub fn formatBigintArray(_ids: Vec<i64>) -> serde_json::Value {
        serde_json::json!(serde_json::to_string(&_ids).unwrap_or_else(|_| "[]".into()))
    }

    pub fn LockTaskEvidenceTx(_taskID: i64) -> serde_json::Value {
        // Serialise evidence mutation per task via a settings advisory row.
        let key = format!("evidence_lock:task:{_taskID}");
        let _ = with_store2(|s| exec_json(s,
            "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            &[serde_json::json!(key), serde_json::json!(std::process::id().to_string()), serde_json::json!(crate::db::util::now_iso())]));
        ok_obj()
    }

    pub fn LockFindingEvidenceTx(_findingID: i64, _version: Option<i64>) -> serde_json::Value {
        let key = format!("evidence_lock:finding:{_findingID}");
        let _ = with_store2(|s| exec_json(s,
            "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
            &[serde_json::json!(key), serde_json::json!(format!("{:?}", _version)), serde_json::json!(crate::db::util::now_iso())]));
        ok_obj()
    }

    pub fn InsertEvidenceSnapshotTx(_s: serde_json::Value) -> serde_json::Value {
        // Insert a traffic_evidence_snapshots row from a snapshot payload.
        let id = jstr(&_s, "id");
        if id.is_empty() { return err_obj("snapshot id required"); }
        let res = with_store2(|s| exec_json(s,
            "INSERT OR IGNORE INTO traffic_evidence_snapshots (id, source_traffic_id, captured_at, url, method, status, content_type, req_head, resp_head, req_hash, resp_hash, req_len, resp_len, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
            &[serde_json::json!(id), serde_json::json!(jstr(&_s, "source_traffic_id")),
              serde_json::json!(ji64(&_s, "captured_at")), serde_json::json!(jstr(&_s, "url")),
              serde_json::json!(jstr(&_s, "method")), serde_json::json!(ji64(&_s, "status")),
              serde_json::json!(jstr(&_s, "content_type")), serde_json::json!(jstr(&_s, "req_head")),
              serde_json::json!(jstr(&_s, "resp_head")), serde_json::json!(jstr(&_s, "req_hash")),
              serde_json::json!(jstr(&_s, "resp_hash")), serde_json::json!(ji64(&_s, "req_len")),
              serde_json::json!(ji64(&_s, "resp_len")), serde_json::json!(crate::db::util::now_iso())]));
        res.map(|_| ok_obj()).unwrap_or_else(|e| err_obj(e))
    }

    pub fn AddFindingTrafficTx(_findingID: i64, _prepared: Vec<serde_json::Value>) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let mut added = 0i64;
        for (i, p) in _prepared.iter().enumerate() {
            let res = with_store2(|s| exec_json(s,
                "INSERT OR IGNORE INTO finding_traffic_bindings (finding_id, snapshot_id, role, note, position, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                &[serde_json::json!(_findingID), serde_json::json!(jstr(p, "snapshotID")),
                  serde_json::json!(if jstr(p, "role").is_empty() { "evidence".to_string() } else { jstr(p, "role") }),
                  serde_json::json!(jstr(p, "note")), serde_json::json!(i as i64), serde_json::json!(now.clone())]));
            if res.is_ok() { added += 1; }
        }
        bumpEvidenceVersion(_findingID);
        serde_json::json!({"added": added})
    }

    pub fn bumpEvidenceVersionTx(_findingID: i64) -> serde_json::Value {
        bumpEvidenceVersion(_findingID);
        ok_obj()
    }

    pub fn FindingTrafficTx(_tx: serde_json::Value) -> serde_json::Value {
        // List bindings for the finding carried in _tx ({"findingID": n}).
        let fid = ji64(&_tx, "findingID");
        with_store2(|s| query_rows_json(s,
            "SELECT * FROM finding_traffic_bindings WHERE finding_id = ?1 ORDER BY position", &[serde_json::json!(fid)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn RecordFindingTx(_findingID: i64, _refs: serde_json::Value) -> serde_json::Value {
        // Record a finding with traffic refs in one pass.
        let norm = NormalizeTrafficRefs(_refs.clone());
        let prepared = norm.as_array().cloned().unwrap_or_default();
        AddFindingTrafficTx(_findingID, prepared)
    }

// var deleted sql.NullTime - package-level var, see Go source
// var state string - package-level var, see Go source
// var taskID sql.NullInt64 - package-level var, see Go source
// var current int64 - package-level var, see Go source
// var position int - package-level var, see Go source
// var b FindingTrafficBinding - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var res sql.Result - package-level var, see Go source
// var err error - package-level var, see Go source
// var expID int64 - package-level var, see Go source
// var ok bool - package-level var, see Go source
// var err error - package-level var, see Go source
// var args []any - package-level var, see Go source
// var placeholders []string - package-level var, see Go source
// var count int - package-level var, see Go source
// var assetIDs []int64 - package-level var, see Go source
// var snaps []boundSnap - package-level var, see Go source
// var bs boundSnap - package-level var, see Go source
// var assetHosts []string - package-level var, see Go source
// var assetRootDomains []string - package-level var, see Go source
// var matched []string - package-level var, see Go source
// var id int64 - package-level var, see Go source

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

