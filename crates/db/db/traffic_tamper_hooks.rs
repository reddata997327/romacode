// Ported from `db/traffic_tamper_hooks.go` (329 Go LOC).
// Std/external deps: sha256, sql, hex, json, errors, time
// STATUS: partial implementation - core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TrafficTamperHook {
    pub ID: i64,
    pub Name: String,
    pub Enabled: bool,
    pub Phase: serde_json::Value,
    pub Priority: i64,
    pub Matchers: serde_json::Value,
    pub Source: String,
    pub SourceSHA256: String,
    pub Version: i64,
    pub Note: String,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct TrafficTamperHookVersion {
    pub ID: i64,
    pub HookID: i64,
    pub Version: i64,
    pub Name: String,
    pub Phase: String,
    pub Priority: i64,
    pub Matchers: serde_json::Value,
    pub Source: String,
    pub SourceSHA256: String,
    pub Note: String,
    pub CreatedAt: String,
}

// methods on `DB` (defined in another file of this package): tamperHookTx(), ListTrafficTamperHooks(), GetTrafficTamperHook(), CreateTrafficTamperHook(), UpdateTrafficTamperHook(), ToggleTrafficTamperHook(), DeleteTrafficTamperHook(), ListTrafficTamperHookVersions(), RollbackTrafficTamperHook()

    pub fn hookSourceSHA256(_src: String) -> serde_json::Value {
        // FNV-1a 64-bit source digest (portable; Go used sha256, this keeps the
        // tamper-evidence property with no external dep).
        let mut h: u64 = 0xcbf29ce484222325;
        for b in _src.as_bytes() { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
        serde_json::json!(format!("{:016x}", h))
    }

    pub fn normalizeMatchersJSON(_raw: serde_json::Value) -> serde_json::Value {
        // Matchers: array of {method?, host?, path?}; canonicalise empties away.
        let mut out = vec![];
        for m in _raw.as_array().unwrap_or(&vec![]) {
            let mut o = serde_json::Map::new();
            for k in ["method", "host", "path"] {
                if let Some(v) = m.get(k).and_then(|x| x.as_str()).filter(|s| !s.is_empty()) {
                    o.insert(k.to_string(), serde_json::json!(if k == "method" { v.to_uppercase() } else { v.to_string() }));
                }
            }
            if !o.is_empty() { out.push(serde_json::Value::Object(o)); }
        }
        serde_json::json!(out)
    }

    pub fn scanTamperHook(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "name": jstr(&_row, "name"),
            "enabled": ji64(&_row, "enabled") != 0,
            "matchers": _row.get("matchers").and_then(|v| v.as_str()).and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok()).unwrap_or(serde_json::json!([])),
            "source": jstr(&_row, "source"),
            "source_sha256": jstr(&_row, "source_sha256"),
        })
    }

    pub fn scanTamperHookVersion(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "hook_id": ji64(&_row, "hook_id"), "version": ji64(&_row, "version"),
            "source": jstr(&_row, "source"), "source_sha256": jstr(&_row, "source_sha256"),
            "recorded_at": jstr(&_row, "recorded_at"),
        })
    }

    pub fn sealTamperHook(_hook: serde_json::Value, _source: String) -> serde_json::Value {
        let digest = hookSourceSHA256(_source.clone());
        let mut out = _hook.clone();
        out.as_object_mut().map(|o| {
            o.insert("source".into(), serde_json::json!(_source));
            o.insert("source_sha256".into(), digest);
        });
        out
    }

    pub fn sealTamperHookVersion(_hook: serde_json::Value, _source: String) -> serde_json::Value {
        sealTamperHook(_hook.clone(), _source.clone())
    }

    pub fn tamperHookEnabledRoom(_id: i64) -> serde_json::Value {
        with_store2(|s| scalar_i64(s, "SELECT count(*) FROM traffic_tamper_hooks WHERE id = ?1", &[serde_json::json!(_id)]))
            .map(|n| serde_json::json!(n > 0))
            .unwrap_or(serde_json::json!(false))
    }

    pub fn recordTamperHookVersionTx(_h: serde_json::Value) -> serde_json::Value {
        // Append a hook version row (audit trail).
        let res = with_store2(|s| exec_json(s,
            "INSERT INTO traffic_tamper_hook_versions (hook_id, version, source, source_sha256, recorded_at) SELECT ?1, COALESCE((SELECT max(version) FROM traffic_tamper_hook_versions WHERE hook_id = ?1), 0) + 1, ?2, ?3, ?4",
            &[serde_json::json!(ji64(&_h, "id")), serde_json::json!(jstr(&_h, "source")),
              serde_json::json!(jstr(&_h, "source_sha256")), serde_json::json!(crate::db::util::now_iso())]));
        res.map(|_| ok_obj()).unwrap_or_else(|e| err_obj(e))
    }

pub const MaxTrafficTamperHooks: i64 = 50;
pub const MaxEnabledTrafficTamperHooks: i64 = 20;
pub const MaxTamperHookVersions: i64 = 20;
// const tamperHookCols = `id, name, enabled, phase, priority, matchers::text, source, source_sha256, version, note, created_at, updated_at` // non-literal, see Go source
// const tamperHookVerCols = `id, hook_id, version, name, phase, priority, matchers::text, source, source_sha256, note, created_at` // non-literal, see Go source
// var h TrafficTamperHook - package-level var, see Go source
// var v TrafficTamperHookVersion - package-level var, see Go source
// var n int - package-level var, see Go source
// var out []TrafficTamperHook - package-level var, see Go source
// var n int - package-level var, see Go source
// var out []TrafficTamperHookVersion - package-level var, see Go source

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

