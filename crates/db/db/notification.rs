// Ported from `db/notification.go` (716 Go LOC).
// Internal deps: notify
// Std/external deps: context, sql, json, errors, fmt, slog, slices, strings
// STATUS: partial implementation - core bodies ported; 15 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct NotificationChannel {
    pub ID: i64,
    pub Name: String,
    pub Kind: String,
    pub Mode: String,
    pub Config: serde_json::Value,
    pub Filter: serde_json::Value,
    pub Enabled: Option<Box<bool>>,
    pub RatePerMin: i64,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct NotificationEvent {
    pub ID: i64,
    pub Kind: String,
    pub FindingID: i64,
    pub Snapshot: serde_json::Value,
    pub CreatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct pending {
    pub eventID: i64,
    pub channelID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct FindingStatusBatchResult {
    pub ID: i64,
    pub From: String,
    pub Found: bool,
    pub Changed: bool,
    pub Notified: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NotificationStats {
    pub Channels: i64,
    pub ChannelsOn: i64,
    pub Pending: i64,
    pub Failed: i64,
    pub SentToday: i64,
    pub BacklogAgeMS: serde_json::Value,
}

impl NotificationChannel {
    pub fn IsEnabled() -> serde_json::Value {
        // Notification master switch (settings.notifications_enabled, default on).
        match with_store2(|s| query_one_json(s, "SELECT value FROM settings WHERE key = 'notifications_enabled'", &[])) {
            Ok(Some(row)) => serde_json::json!(row.get("value").and_then(|v| v.as_str()).map(|s| s != "0" && s != "false").unwrap_or(true)),
            _ => serde_json::json!(true),
        }
    }
}

// methods on `DB` (defined in another file of this package): ListNotificationChannels(), NotificationChannelByID(), SaveNotificationChannel(), SetNotificationChannelEnabled(), DeleteNotificationChannel(), AddNotificationEvent(), FanOutPendingEvents(), NotificationAssetNames(), SetFindingStatusWithNotify(), SetFindingStatusesWithNotify(), NotificationStatsSnapshot()

    pub fn ValidNotifyMode(_m: String) -> serde_json::Value {
        serde_json::json!(matches!(_m.as_str(), "all" | "digest" | "critical" | "off"))
    }

    pub fn scanNotificationChannel(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "name": jstr(&_row, "name"), "kind": jstr(&_row, "kind"),
            "enabled": ji64(&_row, "enabled") != 0, "mode": jstr(&_row, "mode"),
            "rate_per_min": ji64(&_row, "rate_per_min"),
            "config": _row.get("config").and_then(|v| v.as_str()).and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok()).unwrap_or(serde_json::json!({})),
            "filter": _row.get("filter").and_then(|v| v.as_str()).and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok()).unwrap_or(serde_json::json!({})),
        })
    }

    pub fn RecordNotificationEventTx(_kind: String, _findingID: i64, _snap: serde_json::Value) -> serde_json::Value {
        let res = with_store2(|s| exec_json(s,
            "INSERT INTO notification_events (kind, finding_id, snapshot, fanned_out, created_at) VALUES (?1, ?2, ?3, 0, ?4)",
            &[serde_json::json!(_kind.clone()), serde_json::json!(_findingID),
              serde_json::json!(serde_json::to_string(&_snap).unwrap_or_default()), serde_json::json!(crate::db::util::now_iso())]));
        res.map(|_| ok_obj()).unwrap_or_else(|e| err_obj(e))
    }

    pub fn listEnabledNotificationChannelsTx(_ctx: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        with_store2(|s| query_rows_json(s, "SELECT * FROM notification_channels WHERE enabled = 1 ORDER BY id", &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn assetDisplayName(_typ: String, _domain: String, _ip: String, _url: String, _appName: String) -> serde_json::Value {
        if !_domain.is_empty() { return serde_json::json!(_domain); }
        if !_ip.is_empty() { return serde_json::json!(_ip); }
        if !_url.is_empty() { return serde_json::json!(_url); }
        if !_appName.is_empty() { return serde_json::json!(_appName); }
        serde_json::json!(_typ)
    }

    pub fn FindingStatusInvalidatesGoal(_status: String) -> serde_json::Value {
        // A rejected finding invalidates goals proven by it.
        serde_json::json!(matches!(_status.as_str(), "rejected" | "wontfix"))
    }

    pub fn reopenGoalsProvedByNodeTx(_nodeID: i64) -> serde_json::Value {
        // Goals recorded against a node reopen when its proof is invalidated.
        let now = crate::db::util::now_iso();
        let res = with_store2(|s| exec_json(s,
            "UPDATE exploration_nodes SET state = 'open', blocked_reason = NULL, updated_at = ?2 WHERE id = ?1 AND kind = 'goal' AND state IN ('done', 'completed')",
            &[serde_json::json!(_nodeID), serde_json::json!(now.clone())]));
        res.map(|c| serde_json::json!({"reopened": c})).unwrap_or_else(|e| err_obj(e))
    }

    pub fn SetFindingStatusTx(_id: i64, _status: String, _found: bool, _changed: bool, _notified: bool) -> serde_json::Value {
        // Update finding status + goal invalidation + notification event.
        let valid = matches!(_status.as_str(), "open" | "confirmed" | "accepted" | "rejected" | "wontfix");
        if !valid { return err_obj(format!("invalid finding status {_status:?}")); }
        let res = with_store2(|s| exec_json(s, "UPDATE findings SET status = ?2 WHERE id = ?1",
            &[serde_json::json!(_id), serde_json::json!(_status.clone())]));
        if FindingStatusInvalidatesGoal(_status.clone()).as_bool().unwrap_or(false) {
            if let Ok(Some(row)) = with_store2(|s| query_one_json(s, "SELECT node_id FROM findings WHERE id = ?1", &[serde_json::json!(_id)])) {
                if let Some(nid) = row.get("node_id").and_then(|v| v.as_i64()) {
                    let _ = reopenGoalsProvedByNode(nid);
                }
            }
        }
        if _found && _changed && !_notified {
            let _ = RecordNotificationEventTx("finding_status".to_string(), _id, serde_json::json!({"status": _status}));
        }
        res.map(|c| serde_json::json!({"updated": c})).unwrap_or_else(|e| err_obj(e))
    }

pub const NotifyStatePending: &str = "pending";
pub const NotifyStateSending: &str = "sending";
pub const NotifyStateSent: &str = "sent";
pub const NotifyStateFailed: &str = "failed";
pub const NotifyStateSkipped: &str = "skipped";
pub const NotifyModeRealtime: &str = "realtime";
pub const NotifyModeDigest: &str = "digest";
// const notificationChannelCols = `id, name, kind, enabled, config, mode, filter, rate_per_min, created_at, updated_at` // non-literal, see Go source
// var ErrNotificationChannelNotFound = - package-level var, see Go source
// var c NotificationChannel - package-level var, see Go source
// var enabled bool - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ev NotificationEvent - package-level var, see Go source
// var snap notify.Snapshot - package-level var, see Go source
// var toInsert []pending - package-level var, see Go source
// var c NotificationChannel - package-level var, see Go source
// var changed bool - package-level var, see Go source
// var txErr error - package-level var, see Go source
// var GoalInvalidatingFindingStatuses = - package-level var, see Go source
// var assets []int64 - package-level var, see Go source
// var s NotificationStats - package-level var, see Go source

// ---- shared real helpers (part4 files) ------------------------------------
pub fn trunc_chars(s: &str, n: usize) -> String { s.chars().take(n).collect() }
pub fn trunc_bytes(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}
pub fn is_host_char(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'.' || c == b'-' || c == b'_' }
pub fn IsTerminalStatus(s: &str) -> bool { matches!(s, "completed" | "failed" | "cancelled" | "archived" | "timeout") }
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
pub fn retireLessonsIfEmpty(_ids: Vec<i64>) -> serde_json::Value {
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
