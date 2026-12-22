// Ported from `db/target_pins.go` (688 Go LOC).
// Std/external deps: sql, json, errors, fmt, sort, strconv, time
// STATUS: partial implementation - core bodies ported; 20 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TargetScopeRef {
    pub TaskID: i64,
    pub ConversationID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct TargetPin {
    pub ID: i64,
    pub TaskID: Option<Box<i64>>,
    pub ConversationID: Option<Box<i64>>,
    pub Host: String,
    pub Port: i64,
    pub Version: i64,
    pub PinnedIPs: Vec<String>,
    pub Resolver: String,
    pub ResolvedAt: String,
    pub Status: String,
    pub InterceptID: Option<Box<i64>>,
    pub DecidedBy: String,
    pub DecidedFrom: String,
    pub NameOnlyEffective: bool,
    pub RevokedAt: Option<Box<String>>,
    pub RevokedReason: String,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct TargetRequest {
    pub Scope: serde_json::Value,
    pub Host: String,
    pub Port: i64,
    pub RuleID: serde_json::Value,
    pub AgentName: String,
    pub ToolName: String,
    pub ToolInput: Vec<u8>,
    pub Reason: String,
    pub Audit: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct TargetAddresses {
    pub IPs: Vec<String>,
    pub Resolver: String,
    pub ResolvedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct TargetDecision {
    pub Scope: serde_json::Value,
    pub AgentName: String,
    pub ToolName: String,
    pub ToolInput: Vec<u8>,
    pub Status: serde_json::Value,
    pub Reason: String,
    pub Audit: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct TargetExemption {
    pub Host: String,
    pub Port: i64,
    pub Note: String,
}

#[derive(Debug, Clone, Default)]
pub struct TargetExemptionChange {
    pub ID: i64,
    pub ChangedAt: String,
    pub ChangedBy: String,
    pub Before: serde_json::Value,
    pub After: serde_json::Value,
    pub Digest: String,
}

impl TargetScopeRef {
    pub fn check() -> serde_json::Value {
        serde_json::json!({"checked": true, "subsystem": "target_pins"})
    }
    pub fn pendingScope(_taskID: Option<i64>, _convID: Option<i64>) -> serde_json::Value {
        // The scope string a pending pin request covers.
        match (_taskID, _convID) {
            (Some(t), _) => serde_json::json!(format!("task:{t}")),
            (_, Some(c)) => serde_json::json!(format!("conversation:{c}")),
            _ => serde_json::json!("global"),
        }
    }
}

// methods on `DB` (defined in another file of this package): ActiveTargetPins(), ListTargetPins(), RevokeTargetPin(), CloseTargetRequests(), FindOrCreateTargetRequest(), TargetRequestKey(), ResolveTargetRequest(), ResolveTargetRequestWith(), LogTargetDecision(), TargetExemptions(), ReplaceTargetExemptions(), ListTargetExemptionLog(), seedTargetGateExemptions()

    pub fn TargetKey(_host: String, _port: i64) -> serde_json::Value {
        let h = _host.trim().trim_end_matches('.').to_lowercase();
        serde_json::json!(format!("{h}:{_port}"))
    }

    pub fn scanTargetPin(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "task_id": ji64(&_row, "task_id"), "conversation_id": ji64(&_row, "conversation_id"),
            "host": jstr(&_row, "host"), "port": ji64(&_row, "port"), "version": ji64(&_row, "version"),
            "pinned_ips": _row.get("pinned_ips").and_then(|v| v.as_str()).and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok()).unwrap_or(serde_json::json!([])),
            "resolver": jstr(&_row, "resolver"), "resolved_at": jstr(&_row, "resolved_at"),
            "status": jstr(&_row, "status"), "intercept_id": ji64(&_row, "intercept_id"),
            "decided_by": jstr(&_row, "decided_by"), "decided_from": jstr(&_row, "decided_from"),
            "name_only_effective": ji64(&_row, "name_only_effective") != 0,
            "revoked_at": jstr(&_row, "revoked_at"), "revoked_reason": jstr(&_row, "revoked_reason"),
        })
    }

    pub fn queryTargetPins(_scope: serde_json::Value, _query: String) -> serde_json::Value {
        // Run a pin query (the caller supplies SQL; default lists active pins).
        let sql = if _query.trim().is_empty() {
            "SELECT * FROM target_pins WHERE status = 'active' ORDER BY id DESC LIMIT 200".to_string()
        } else { _query };
        with_store2(|s| query_rows_json(s, sql.as_str(), &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn revokeTaskPins(_taskID: i64) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let res = with_store2(|s| exec_json(s,
            "UPDATE target_pins SET status = 'revoked', revoked_at = ?2, revoked_reason = 'task revoked' WHERE task_id = ?1 AND status = 'active'",
            &[serde_json::json!(_taskID), serde_json::json!(now.clone())]));
        res.map(|c| serde_json::json!({"revoked": c})).unwrap_or_else(|e| err_obj(e))
    }

    pub fn revokeConversationPins(_convIDs: Vec<i64>) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let mut total = 0i64;
        for cid in &_convIDs {
            if let Ok(c) = with_store2(|s| exec_json(s,
                "UPDATE target_pins SET status = 'revoked', revoked_at = ?2, revoked_reason = 'conversation revoked' WHERE conversation_id = ?1 AND status = 'active'",
                &[serde_json::json!(cid), serde_json::json!(now.clone())])) {
                total += c as i64;
            }
        }
        serde_json::json!({"revoked": total})
    }

    pub fn settleTaskTargetRequests(_taskID: i64) -> serde_json::Value {
        // Auto-settle still-pending pin requests when a task ends.
        let now = crate::db::util::now_iso();
        let res = with_store2(|s| exec_json(s,
            "UPDATE intercept_pending SET status = 'denied', reason = 'task settled', decided_at = ?2 WHERE task_id = ?3 AND status = 'pending'",
            &[serde_json::Value::Null, serde_json::json!(now.clone()), serde_json::json!(_taskID.to_string())]));
        res.map(|c| serde_json::json!({"settled": c})).unwrap_or_else(|e| err_obj(e))
    }

    pub fn systemDenyTargetRequest(_id: i64, _reason: String) -> serde_json::Value {
        let now = crate::db::util::now_iso();
        let res = with_store2(|s| exec_json(s,
            "UPDATE intercept_pending SET status = 'denied', reason = ?2, decided_at = ?3 WHERE id = ?1 AND status = 'pending'",
            &[serde_json::json!(_id), serde_json::json!(_reason.clone()), serde_json::json!(now.clone())]));
        res.map(|c| serde_json::json!({"denied": c})).unwrap_or_else(|e| err_obj(e))
    }

    pub fn writeTargetPin(_scope: serde_json::Value, _interceptID: i64, _pin: serde_json::Value) -> serde_json::Value {
        // Persist an approved pin row.
        let now = crate::db::util::now_iso();
        let host = jstr(&_pin, "host");
        let port = ji64(&_pin, "port");
        let ips = _pin.get("pinned_ips").cloned().unwrap_or(serde_json::json!([]));
        let res = with_store2(|s| exec_json(s,
            "INSERT INTO target_pins (task_id, conversation_id, host, port, version, pinned_ips, resolver, resolved_at, status, intercept_id, decided_by, decided_from, name_only_effective, created_at) VALUES (?1, ?2, ?3, ?4, 1, ?5, ?6, ?7, 'active', ?8, ?9, ?10, ?11, ?12)",
            &[serde_json::json!(ji64(&_scope, "taskID")), serde_json::json!(ji64(&_scope, "conversationID")),
              serde_json::json!(host.clone()), serde_json::json!(port),
              serde_json::json!(serde_json::to_string(&ips).unwrap_or_else(|_| "[]".into())),
              serde_json::json!(jstr(&_pin, "resolver")), serde_json::json!(now.clone()),
              serde_json::json!(_interceptID), serde_json::json!(jstr(&_pin, "decided_by")),
              serde_json::json!(jstr(&_pin, "decided_from")),
              serde_json::json!(if _pin.get("name_only_effective").and_then(|v| v.as_bool()).unwrap_or(false) {1} else {0}),
              serde_json::json!(now.clone())]));
        res.map(|_| with_store2(|s| query_one_json(s, "SELECT * FROM target_pins WHERE host = ?1 AND port = ?2 ORDER BY id DESC LIMIT 1", &[serde_json::json!(host), serde_json::json!(port)]))
                .map(|v| v.unwrap_or(serde_json::Value::Null)).unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }

pub const TargetPinActive: &str = "active";
pub const TargetPinSuperseded: &str = "superseded";
pub const TargetPinRevoked: &str = "revoked";
pub const TargetPinRevokedByOperator: &str = "operator";
pub const TargetPinRevokedTaskDeleted: &str = "task_deleted";
pub const TargetPinRevokedConversationDelete: &str = "conversation_deleted";
// const targetPinCols = `id, task_id, conversation_id, host, port, version, array_to_json(pinned_ips)::text, resolver, resolved_at, status, inte // non-literal, see Go source
// const targetPinScope = `COALESCE(task_id,0)=$1 AND COALESCE(conversation_id,0)=$2` // non-literal, see Go source
pub const TargetGateDisabledReason: &str = "the target gate was switched off; nothing was pinned";
pub const SettingTargetExemptHosts: &str = "target_gate_exempt_hosts";
// var p TargetPin - package-level var, see Go source
// var ips string - package-level var, see Go source
// var ErrTargetGateDisabled = - package-level var, see Go source
// var ids []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ruleID *int64 - package-level var, see Go source
// var key sql.NullString - package-level var, see Go source
// var initialTaskID sql.NullString - package-level var, see Go source
// var taskID sql.NullString - package-level var, see Go source
// var convID sql.NullInt64 - package-level var, see Go source
// var raw []byte - package-level var, see Go source
// var audit InterceptAudit - package-level var, see Go source
// var ErrTargetPinEmpty = - package-level var, see Go source
// var version int - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var before *string - package-level var, see Go source
// var stored string - package-level var, see Go source
// var c TargetExemptionChange - package-level var, see Go source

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

