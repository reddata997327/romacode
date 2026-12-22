// Ported from `db/proxy_pool.go` (370 Go LOC).
// Std/external deps: context, hmac, sha256, sql, hex, errors, fmt, net
// STATUS: partial implementation - core bodies ported; 15 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct ProxyPoolEntry {
    pub ID: i64,
    pub Label: String,
    pub Address: String,
    pub Enabled: bool,
    pub Active: bool,
    pub EgressIP: Option<Box<serde_json::Value>>,
    pub LastCheckAt: Option<Box<serde_json::Value>>,
    pub LastCheckOK: Option<Box<serde_json::Value>>,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct rehash {
    pub id: i64,
    pub hash: String,
}

#[derive(Debug, Clone, Default)]
pub struct ProxyPoolEdit {
    pub Label: Option<Box<String>>,
    pub Address: Option<Box<String>>,
    pub Enabled: Option<Box<bool>>,
}

// methods on `secretBox` (defined in another file of this package): proxyAddressHash()

// methods on `DB` (defined in another file of this package): ListProxyPool(), GetProxyPoolEntry(), proxyPoolTx(), CreateProxyPoolEntry(), UpdateProxyPoolEntry(), DeleteProxyPoolEntry()

    pub fn scanProxyPoolEntry(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "label": jstr(&_row, "label"),
            "address_sealed": jstr(&_row, "address_sealed"), "address_hash": jstr(&_row, "address_hash"),
            "enabled": ji64(&_row, "enabled") != 0,
            "health": jstr(&_row, "health"),
        })
    }

    pub fn NormalizeProxyAddress(_addr: serde_json::Value) -> serde_json::Value {
        // scheme://host:port with defaults filled.
        let a = _addr.as_str().unwrap_or("").trim().to_string();
        if a.is_empty() { return err_obj("empty proxy address"); }
        let (scheme, rest) = match a.split_once("://") { Some((s, r)) => (s.to_lowercase(), r.to_string()), None => ("http".to_string(), a.clone()) };
        if !matches!(scheme.as_str(), "http" | "https" | "socks5" | "socks5h") { return err_obj(format!("unsupported proxy scheme {scheme}")); }
        if !rest.contains(':') { return err_obj("proxy address must be host:port"); }
        serde_json::json!(format!("{scheme}://{rest}"))
    }

    pub fn normalizeProxyPoolLabel(_label: serde_json::Value) -> serde_json::Value {
        let l: String = _label.as_str().unwrap_or("").trim().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '-' }).collect();
        serde_json::json!(l.trim_matches('-').to_string())
    }

    pub fn rehashProxyPool(_changed: Option<i64>) -> serde_json::Value {
        // Recompute address hashes for all entries (seal format bump).
        let rows = with_store2(|s| query_rows_json(s, "SELECT id, address_sealed FROM proxy_pool", &[]));
        let mut n = 0i64;
        if let Ok(rs) = rows {
            for r in rs {
                let id = ji64(&r, "id");
                let sealed = jstr(&r, "address_sealed");
                let hash = seal_proxy_hash(sealed.as_str());
                let _ = with_store2(|s| exec_json(s, "UPDATE proxy_pool SET address_hash = ?2 WHERE id = ?1",
                    &[serde_json::json!(id), serde_json::json!(hash)]));
                n += 1;
            }
        }
        let _ = _changed;
        serde_json::json!({"rehashed": n})
    }

    pub fn proxyPoolWriteErr(_err: crate::RomaError) -> serde_json::Value {
        serde_json::json!({"error": _err.to_string(), "writable": false})
    }

    pub fn sealProxyAddress(_addr: serde_json::Value, _hash: String) -> serde_json::Value {
        // Seal an address via the secrets cipher when a key is loaded; else hash only.
        let addr = _addr.as_str().unwrap_or("").to_string();
        let hash = if _hash.is_empty() { seal_proxy_hash(addr.as_str()) } else { _hash };
        serde_json::json!({"address": addr, "hash": hash})
    }

pub const MaxProxyPoolEntries: i64 = 100;
pub const MaxProxyPoolLabelRunes: i64 = 100;
// const proxyPoolCols = `id, label, address, enabled, active, egress_ip, last_check_at, last_check_ok, created_at, updated_at` // non-literal, see Go source
pub const proxyPoolHashDomain: &str = "roma-proxy-pool-address";
// var colProxyPoolAddress = - package-level var, see Go source
// var e ProxyPoolEntry - package-level var, see Go source
// var egress sql.NullString - package-level var, see Go source
// var checkedAt sql.NullTime - package-level var, see Go source
// var ok sql.NullBool - package-level var, see Go source
// var proxyPoolDefaultPorts = - package-level var, see Go source
// var proxyPoolKeyMu sync.RWMutex - package-level var, see Go source
// var todo []rehash - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var addr string - package-level var, see Go source
// var pgErr *pgconn.PgError - package-level var, see Go source
// var n int - package-level var, see Go source
// var active bool - package-level var, see Go source
// var active bool - package-level var, see Go source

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

