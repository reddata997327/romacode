// Ported from `db/finding_assets.go` (789 Go LOC).
// Std/external deps: json, net, slices, sort, strconv, strings, time
// STATUS: partial implementation - core bodies ported; 10 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct FindingAssetNode {
    pub Key: String,
    pub Parent: String,
    pub Kind: serde_json::Value,
    pub Label: String,
    pub AssetID: i64,
    pub CompanyID: i64,
    pub _self: i64,
    pub Total: i64,
    pub Critical: i64,
    pub High: i64,
    pub Medium: i64,
    pub Low: i64,
    pub LastFoundAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct FindingAssetTree {
    pub Nodes: Vec<serde_json::Value>,
    pub FindingTotal: i64,
    pub Truncated: bool,
    pub DroppedKinds: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct assetRow {
    pub id: i64,
    pub kind: String,
    pub companyID: i64,
    pub domain: String,
    pub rootDomain: String,
    pub ip: String,
    pub url: String,
    pub port: i64,
    pub serviceType: String,
    pub appName: String,
}

#[derive(Debug, Clone, Default)]
pub struct findingAssetHit {
    pub severity: String,
    pub ts: String,
    pub assetIDs: Vec<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct missingHosts {
    pub services: Vec<serde_json::Value>,
    pub domains: Vec<serde_json::Value>,
    pub ips: Vec<serde_json::Value>,
    pub roots: Vec<serde_json::Value>,
}

impl assetRow {
    pub fn coverageNode() -> serde_json::Value {
        serde_json::json!({"kind": "asset", "coverage": true})
    }
    pub fn label(_id: i64) -> serde_json::Value {
        serde_json::json!(format!("asset:{}", _id))
    }
    pub fn hostPort(_host: String, _port: i64) -> serde_json::Value {
        if _port > 0 { serde_json::json!(format!("{}:{}", _host, _port)) } else { serde_json::json!(_host) }
    }
}

// methods on `DB` (defined in another file of this package): BuildFindingAssetTree(), buildFindingAssetTree(), loadFindingAssetRows(), loadAssetsByHost(), assembleFindingAssetNodes(), attachCompanyNodes(), applyAssetScope(), resolveCompany()

impl missingHosts {
    pub fn empty() -> serde_json::Value {
        serde_json::json!({"nodes": [], "byID": {}})
    }
}

    pub fn scanAssetRows(_rows: serde_json::Value) -> serde_json::Value {
        // Canonicalise asset rows for finding-asset trees.
        let rows = _rows.as_array().cloned().unwrap_or_default();
        let mut out = vec![];
        for r in rows {
            let host = if jstr(&r, "domain").is_empty() { jstr(&r, "ip") } else { jstr(&r, "domain") };
            out.push(serde_json::json!({
                "id": ji64(&r, "id"),
                "type": jstr(&r, "type"),
                "host": host,
                "port": ji64(&r, "port"),
                "url": jstr(&r, "url"),
            }));
        }
        serde_json::json!(out)
    }

    pub fn countFinding(_n: serde_json::Value, _h: serde_json::Value) -> serde_json::Value {
        // Count findings per host: _n is the node, _h the counter map.
        let key = jstr(&_n, "host");
        serde_json::json!(_h.get(&key).and_then(|v| v.as_i64()).unwrap_or(0))
    }

    pub fn missingParents(_byID: serde_json::Value) -> serde_json::Value {
        // Keys referenced as parents but not present in the map.
        let mut out = vec![];
        if let Some(obj) = _byID.as_object() {
            for (_k, v) in obj {
                if let Some(pid) = v.get("parent_id").and_then(|p| p.as_i64()) {
                    if pid > 0 && !obj.contains_key(&pid.to_string()) {
                        out.push(serde_json::json!(pid));
                    }
                }
            }
        }
        serde_json::json!(out)
    }

    pub fn keysOf(_m: serde_json::Value) -> Vec<serde_json::Value> {
        _m.as_object().map(|o| o.keys().cloned().map(|k| serde_json::json!(k)).collect()).unwrap_or_default()
    }

    pub fn isIPLiteral(_host: String) -> serde_json::Value {
        serde_json::json!(_host.parse::<std::net::Ipv4Addr>().is_ok() || _host.parse::<std::net::Ipv6Addr>().is_ok())
    }

    pub fn sortFindingAssetNodes(_nodes: Vec<serde_json::Value>) -> serde_json::Value {
        // Stable order: type rank, then host, then id.
        let mut nodes = _nodes;
        nodes.sort_by_cached_key(|n| (
            match jstr(n, "type").as_str() { "root_domain" => 0, "subdomain" => 1, "ip" => 2, _ => 3 },
            jstr(n, "host"),
            ji64(n, "id"),
        ));
        serde_json::json!(nodes)
    }

    pub fn truncateFindingAssetTree(_tree: serde_json::Value, _maxNodes: i64) -> serde_json::Value {
        let mut out = _tree.clone();
        if let Some(nodes) = out.get_mut("nodes").and_then(|v| v.as_array_mut()) {
            nodes.truncate(_maxNodes.max(0) as usize);
        }
        out
    }

    pub fn assetIDContainments(_ids: Vec<i64>) -> Vec<serde_json::Value> {
        // Pairs (parent, child) where one asset id contains the other via links.
        let mut out = vec![];
        for id in &_ids {
            let rows = with_store2(|s| query_rows_json(s,
                "SELECT l.asset_id AS child, a2.id AS parent FROM task_asset_links l JOIN task_asset_links l2 ON l2.task_id = l.task_id JOIN assets a2 ON a2.id = l2.asset_id AND a2.type IN ('root_domain','ip') JOIN assets a ON a.id = l.asset_id WHERE l.asset_id = ?1 AND a.root_domain = a2.domain LIMIT 5",
                &[serde_json::json!(id)]));
            if let Ok(rs) = rows { out.extend(rs); }
        }
        out
    }

pub const FindingUnassignedAsset: &str = "__none__";
pub const findingAssetTreeMaxNodes: i64 = 3000;
// const findingAssetSelectCols = `a.id, a.type, COALESCE(a.company_id,0), // non-literal, see Go source
// var h findingAssetHit - package-level var, see Go source
// var aidsJSON string - package-level var, see Go source
// var direct []*FindingAssetNode - package-level var, see Go source
// var parent string - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var name string - package-level var, see Go source
// var err error - package-level var, see Go source
// var exists bool - package-level var, see Go source
// var assetID int64 - package-level var, see Go source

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

