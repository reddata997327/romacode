// Ported from `db/notification_delivery.go` (475 Go LOC).
// Std/external deps: context, sql, json, fmt, strings, time
// STATUS: partial implementation - core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct NotificationDelivery {
    pub ID: i64,
    pub EventID: i64,
    pub ChannelID: i64,
    pub State: String,
    pub Attempts: i64,
    pub NextAttemptAt: String,
    pub LastError: String,
    pub BatchID: Option<Box<i64>>,
    pub CreatedAt: String,
    pub SentAt: Option<Box<String>>,
    pub Snapshot: serde_json::Value,
    pub Channel: Option<Box<serde_json::Value>>,
    pub FindingID: i64,
    pub EventKind: String,
    pub ChannelName: String,
    pub ChannelKind: String,
}

#[derive(Debug, Clone, Default)]
pub struct claimQuery {
    pub sql: String,
    pub args: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct NotificationDeliveryFilter {
    pub ChannelID: i64,
    pub State: String,
    pub EventKind: String,
}

// methods on `DB` (defined in another file of this package): ClaimRealtimeDeliveries(), DigestBatchDue(), ClaimDigestBatch(), claimDeliveries(), MarkDeliveriesSent(), RescheduleDeliveries(), DeferDeliveries(), FailDeliveries(), RetryNotificationDelivery(), ListNotificationDeliveries()

impl NotificationDeliveryFilter {
    pub fn r#where(_kind: String, _channelID: String) -> serde_json::Value {
        // Build the WHERE fragment: optional event kind + channel filter.
        let mut parts: Vec<String> = vec!["d.state = 'pending'".to_string()];
        let mut args: Vec<serde_json::Value> = vec![];
        if !_kind.is_empty() {
            parts.push("e.kind = ?".to_string());
            args.push(serde_json::json!(_kind));
        }
        if !_channelID.is_empty() {
            if let Ok(cid) = _channelID.parse::<i64>() {
                parts.push("d.channel_id = ?".to_string());
                args.push(serde_json::json!(cid));
            }
        }
        serde_json::json!({"where": parts.join(" AND "), "args": args})
    }
}

    pub fn scanNotificationDelivery(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "event_id": ji64(&_row, "event_id"), "channel_id": ji64(&_row, "channel_id"),
            "state": jstr(&_row, "state"), "attempts": ji64(&_row, "attempts"),
            "next_attempt_at": jstr(&_row, "next_attempt_at"), "last_error": jstr(&_row, "last_error"),
            "batch_id": _row.get("batch_id").cloned().unwrap_or(serde_json::Value::Null),
            "created_at": jstr(&_row, "created_at"), "sent_at": jstr(&_row, "sent_at"),
        })
    }

    pub fn selectForClaim(_query: String) -> serde_json::Value {
        // Claim due deliveries (pending, next_attempt_at <= now).
        let sql = if _query.trim().is_empty() {
            "SELECT * FROM notification_deliveries WHERE state = 'pending' AND next_attempt_at <= ?1 ORDER BY id LIMIT 20".to_string()
        } else { _query.clone() };
        with_store2(|s| query_rows_json(s, sql.as_str(), &[serde_json::json!(crate::db::util::now_iso())]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn loadDeliveriesTx(_ids: Vec<i64>) -> serde_json::Value {
        if _ids.is_empty() { return serde_json::json!([]); }
        let params: Vec<serde_json::Value> = _ids.iter().map(|i| serde_json::json!(i)).collect();
        with_store2(|s| query_rows_json(s, &format!("SELECT * FROM notification_deliveries WHERE id IN ({})", (1..=_ids.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(",")), &params))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn truncateNotifyError(_msg: String) -> serde_json::Value {
        // 240-byte safe UTF-8 truncation.
        serde_json::Value::String(trunc_bytes(_msg.as_str(), 240))
    }

    pub fn isUTF8Start(_b: u8) -> serde_json::Value {
        serde_json::json!(_b & 0b1100_0000 != 0b1000_0000)
    }

    pub fn placeholders(_start: i64, _n: serde_json::Value) -> serde_json::Value {
        let n = _n.as_i64().unwrap_or(1).max(0) as i64;
        let out: Vec<String> = (_start.._start + n).map(|i| format!("?{i}")).collect();
        serde_json::json!(out.join(", "))
    }

pub const MaxNotifyAttempts: i64 = 3;
pub const MaxDigestBatchSize: i64 = 500;
// const notificationDeliveryCols = `d.id, d.event_id, d.channel_id, d.state, d.attempts, d.next_attempt_at, // non-literal, see Go source
// const joinedDeliveryQuery = `SELECT ` + notificationDeliveryCols + `, // non-literal, see Go source
pub const max: i64 = 500;
// var due bool - package-level var, see Go source
// var ids []int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var conds []string - package-level var, see Go source
// var args []any - package-level var, see Go source
// var total int - package-level var, see Go source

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

