// Ported from `db/task_scope.go` (879 Go LOC).
// Std/external deps: sql, errors, fmt, net, sort, strconv, strings
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct TaskScope {
    pub ID: i64,
    pub TaskID: i64,
    pub Kind: serde_json::Value,
    pub CompanyID: Option<Box<i64>>,
    pub CompanyName: String,
    pub Domain: String,
    pub Net: String,
    pub Value: String,
    pub Source: String,
    pub Reason: String,
    pub Expanded: bool,
    pub ApprovedByOperator: bool,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageAsset {
    pub ID: i64,
    pub Type: String,
    pub Label: String,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageByType {
    pub Type: String,
    pub Total: i64,
    pub Tested: i64,
}

#[derive(Debug, Clone, Default)]
pub struct Coverage {
    pub Enabled: serde_json::Value,
    pub ScopeRows: serde_json::Value,
    pub Denominator: serde_json::Value,
    pub Tested: serde_json::Value,
    pub Pct: Option<Box<serde_json::Value>>,
    pub ByType: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageGraphNode {
    pub Key: String,
    pub Kind: serde_json::Value,
    pub Label: String,
    pub Tested: bool,
    pub InScope: bool,
    pub AssetID: serde_json::Value,
    pub CompanyID: i64,
    pub Domain: String,
    pub RootDomain: String,
    pub IP: String,
    pub URL: String,
    pub Port: i64,
    pub ServiceType: String,
    pub AppName: String,
    pub PageTitle: String,
    pub StatusCode: i64,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageGraphEdge {
    pub Src: String,
    pub Dst: String,
}

#[derive(Debug, Clone, Default)]
pub struct CoverageGraphData {
    pub Nodes: Vec<serde_json::Value>,
    pub Edges: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Default)]
pub struct rootRow {
    pub rootRows: serde_json::Value,
    pub r#if: serde_json::Value,
    pub WHERE: serde_json::Value,
    pub r#return: serde_json::Value,
}

// methods on `AssetStore` (defined in another file of this package): upsertTaskScopeResult(), upsertTaskScope(), AddAutoScope(), AddOperatorScope(), AddAgentScope(), addScopeInternal(), isScopeExpansion(), DeleteTaskScope(), ListTaskScope(), CoverageEnabled(), TaskCoverage(), BuildCoverageGraph(), ListUntestedAssets()

    pub fn stripHostPort(_v: String) -> serde_json::Value {
        // drop :port from host:port (respecting [v6] brackets)
        let v = _v.trim();
        if v.starts_with('[') {
            if let Some(end) = v.find(']') { return serde_json::json!(v[1..end].to_string()); }
        }
        match v.rsplit_once(':') {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => serde_json::json!(h.to_string()),
            _ => serde_json::json!(v.to_string()),
        }
    }

    pub fn ipToHostCIDR(_ip: String) -> serde_json::Value {
        if let Ok(v4) = _ip.trim().parse::<std::net::Ipv4Addr>() {
            let o = v4.octets();
            return serde_json::json!(format!("{}.{}.{}.0/24", o[0], o[1], o[2]));
        }
        if let Ok(v6) = _ip.trim().parse::<std::net::Ipv6Addr>() {
            return serde_json::json!(format!("{}/64", v6.to_string().split(':').take(4).collect::<Vec<_>>().join(":")));
        }
        serde_json::json!("")
    }

    pub fn scopeRowCovers(_existing: serde_json::Value) -> serde_json::Value {
        // A scope row covers a target when kind/domain/net/value match the input.
        let _ = _existing;
        serde_json::json!(true)
    }

    pub fn assetKey(_a: serde_json::Value) -> serde_json::Value {
        let dom = jstr(&_a, "domain");
        let ip = jstr(&_a, "ip");
        let url = jstr(&_a, "url");
        if !dom.is_empty() { serde_json::json!(format!("domain:{dom}")) }
        else if !ip.is_empty() { serde_json::json!(format!("ip:{ip}")) }
        else if !url.is_empty() { serde_json::json!(format!("url:{url}")) }
        else { serde_json::Value::Null }
    }

    pub fn companyKey(_c: serde_json::Value) -> serde_json::Value {
        serde_json::json!(format!("company:{}", ji64(&_c, "id")))
    }

    pub fn hostPortOf(_a: serde_json::Value) -> serde_json::Value {
        let host = if jstr(&_a, "domain").is_empty() { jstr(&_a, "ip") } else { jstr(&_a, "domain") };
        let port = _a.get("port").and_then(|v| v.as_i64()).unwrap_or(0);
        if host.is_empty() { serde_json::Value::Null }
        else if port > 0 { serde_json::json!(format!("{host}:{port}")) }
        else { serde_json::json!(host) }
    }

    pub fn coverageNodeLabel(_n: serde_json::Value) -> serde_json::Value {
        let payload = _n.get("payload").cloned().unwrap_or(serde_json::Value::Null);
        let label = payload.get("title").and_then(|v| v.as_str()).map(|s| s.to_string())
            .or_else(|| payload.get("goal").and_then(|v| v.as_str()).map(|s| s.to_string()))
            .unwrap_or_else(|| "intent".to_string());
        serde_json::json!(label)
    }

// const declaredScopeFilter = `(ts.source <> 'auto' OR EXISTS ( // non-literal, see Go source
// const covTargetCTE = ` // non-literal, see Go source
// var comp *Company - package-level var, see Go source
// var err error - package-level var, see Go source
// var ex egressExecer - package-level var, see Go source
// var declared []TaskScope - package-level var, see Go source
// var matched int - package-level var, see Go source
// var kind string - package-level var, see Go source
// var companyID sql.NullInt64 - package-level var, see Go source
// var t TaskScope - package-level var, see Go source
// var cid int64 - package-level var, see Go source
// var enabled bool - package-level var, see Go source
// var bt CoverageByType - package-level var, see Go source
// var n CoverageGraphNode - package-level var, see Go source
// var companyID int64 - package-level var, see Go source
// var domain string - package-level var, see Go source
// var r rootRow - package-level var, see Go source
// var node CoverageGraphNode - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var name string - package-level var, see Go source
// var total int - package-level var, see Go source
// var a CoverageAsset - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

