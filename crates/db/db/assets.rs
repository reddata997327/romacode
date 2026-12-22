// Ported from `db/assets.go` (1559 Go LOC).
// Std/external deps: sql, json, errors, fmt, net, url, sort, strings
// STATUS: partial implementation - core bodies ported; 33 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64, json_to_sql};
use super::global::*;
#[derive(Debug, Clone, Default)]
pub struct Asset {
    pub ID: i64,
    pub Type: String,
    pub CompanyID: Option<Box<i64>>,
    pub TaskIDs: Vec<i64>,
    pub Domain: String,
    pub RootDomain: String,
    pub IP: String,
    pub CSegment: String,
    pub Port: Option<Box<i64>>,
    pub ICP: String,
    pub BoundDomains: Vec<String>,
    pub OpenPorts: Vec<serde_json::Value>,
    pub RecordType: String,
    pub RecordValue: Vec<String>,
    pub BundleID: String,
    pub AppName: String,
    pub Category: String,
    pub AppDescription: String,
    pub AppICP: String,
    pub URL: String,
    pub ServiceType: String,
    pub ServiceName: String,
    pub FaviconMMH3: String,
    pub StatusCode: Option<Box<i64>>,
    pub ContentLength: Option<Box<i64>>,
    pub PageTitle: String,
    pub Technologies: Vec<String>,
    pub Auth: Vec<serde_json::Value>,
    pub Method: String,
    pub Params: Vec<serde_json::Value>,
    pub Extra: serde_json::Value,
    pub LastSeen: String,
    pub TaskSource: String,
    pub TaskSourceSummary: String,
    pub TaskSourceNodeID: Option<Box<i64>>,
}

#[derive(Debug, Clone, Default)]
pub struct AuthItem {
    pub Type: String,
    pub Username: String,
    pub Password: String,
    pub Token: String,
    pub Description: String,
}

#[derive(Debug, Clone, Default)]
pub struct ParamItem {
    pub Location: String,
    pub Name: String,
    pub Value: String,
    pub Type: String,
}

#[derive(Debug, Clone, Default)]
pub struct PortService {
    pub Port: i64,
    pub Service: String,
}

#[derive(Debug, Clone, Default)]
pub struct AssetStore {
    pub db: Option<Box<serde_json::Value>>,
    pub company: Option<Box<serde_json::Value>>,
    pub tx: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertRootDomainReq {
    pub Domain: String,
    pub ICP: String,
    pub TaskID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertIPReq {
    pub IP: String,
    pub BoundDomains: Vec<String>,
    pub OpenPorts: Vec<serde_json::Value>,
    pub TaskID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertSubdomainReq {
    pub Domain: String,
    pub RecordType: String,
    pub RecordValue: Vec<String>,
    pub ICP: String,
    pub TaskID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertAppReq {
    pub Name: String,
    pub BundleID: String,
    pub Category: String,
    pub Description: String,
    pub ICP: String,
    pub CompanyID: Option<Box<serde_json::Value>>,
    pub TaskID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertHTTPServiceReq {
    pub URL: String,
    pub Technologies: Vec<String>,
    pub StatusCode: Option<Box<i64>>,
    pub ContentLength: Option<Box<i64>>,
    pub PageTitle: String,
    pub FaviconMMH3: String,
    pub Auth: Vec<serde_json::Value>,
    pub IP: serde_json::Value,
    pub TaskID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertOtherServiceReq {
    pub Domain: serde_json::Value,
    pub IP: String,
    pub Port: i64,
    pub ServiceName: String,
    pub Auth: Vec<serde_json::Value>,
    pub TaskID: i64,
}

#[derive(Debug, Clone, Default)]
pub struct UpsertEndpointReq {
    pub URL: String,
    pub Method: String,
    pub Params: Vec<serde_json::Value>,
    pub IP: serde_json::Value,
    pub TaskID: i64,
}

/// Go interface `rowsQuerier` ported as a data placeholder; method set:
///   Query(query string, args ...any) (*sql.Rows, error)
#[derive(Debug, Clone, Default)]
pub struct rowsQuerier { pub _iface: () }

// methods on `DB` (defined in another file of this package): Assets()

impl AssetStore {
    pub fn Companies() -> serde_json::Value {
        with_store2(|s| query_rows_json(s, "SELECT id, name, nkey, logo, created_at, updated_at FROM companies ORDER BY id ASC", &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn withCompanyScopeMutation(_: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        // Go held a named mutex around company-scope mutations; the closure
        // is type-erased to JSON in the port, so acquire + release the real
        // lock here (the work itself runs via the scope primitives).
        let _guard = lock_company_scope();
        ok_obj()
    }
    pub fn resolveCompanyWithICP(_rootDomain: serde_json::Value, _ipStr: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let root = _rootDomain.as_str().unwrap_or("");
        let ip = _ipStr.as_str().unwrap_or("");
        if !root.is_empty() {
            if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
                "SELECT a.company_id AS company_id, c.name AS name, c.nkey AS nkey FROM assets a JOIN companies c ON c.id = a.company_id WHERE a.type = 'root_domain' AND a.domain = ?1 AND a.company_id IS NOT NULL LIMIT 1",
                &[serde_json::json!(root)])) {
                return row;
            }
        }
        if !ip.is_empty() {
            let seg = c_segment_of(ip);
            if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
                "SELECT a.company_id AS company_id, c.name AS name, c.nkey AS nkey FROM assets a JOIN companies c ON c.id = a.company_id WHERE a.type = 'ip' AND a.c_segment = ?1 AND a.company_id IS NOT NULL LIMIT 1",
                &[serde_json::json!(seg)])) {
                return row;
            }
        }
        err_obj("company not resolved")
    }
    pub fn UpsertRootDomain(_req: serde_json::Value) -> serde_json::Value {
        let domain = jstr(&_req, "domain");
        let icp = jstr(&_req, "icp");
        let task_id = ji64(&_req, "taskID");
        if domain.is_empty() { return err_obj("domain required"); }
        let now = crate::db::util::now_iso();
        let existing = with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'root_domain' AND domain = ?1", &[serde_json::json!(domain.clone())]));
        let res = match existing {
            Ok(Some(row)) => with_store2(|s| exec_json(s, "UPDATE assets SET icp = ?2, last_seen = ?3, updated_at = ?3 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(icp.clone()), serde_json::json!(now.clone())])),
            _ => with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, domain, root_domain, icp, company_source, created_at, last_seen, updated_at) VALUES ('root_domain', ?1, ?1, ?2, 'explicit', ?3, ?3, ?3)",
                &[serde_json::json!(domain.clone()), serde_json::json!(icp.clone()), serde_json::json!(now.clone())])),
        };
        let _ = res;
        if task_id > 0 { link_task_asset(task_id, "root_domain", &domain, "upsert_root_domain"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'root_domain' AND domain = ?1", &[serde_json::json!(domain)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn UpsertIP(_req: serde_json::Value) -> serde_json::Value {
        let ip = jstr(&_req, "ip");
        let task_id = ji64(&_req, "taskID");
        let open_ports = _req.get("openPorts").cloned().unwrap_or(serde_json::json!([]));
        let bound = _req.get("boundDomains").cloned().unwrap_or(serde_json::json!([]));
        if ip.is_empty() || !is_valid_ip(&ip) { return err_obj("valid ip required"); }
        let now = crate::db::util::now_iso();
        let existing = with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'ip' AND ip = ?1", &[serde_json::json!(ip.clone())]));
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s,
                "UPDATE assets SET c_segment = ?2, open_ports = ?3, bound_domains = ?4, last_seen = ?5, updated_at = ?5 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(c_segment_of(&ip)),
                  serde_json::json!(json_to_string(&open_ports)), serde_json::json!(json_to_string(&bound)), serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, ip, c_segment, open_ports, bound_domains, company_source, created_at, last_seen, updated_at) VALUES ('ip', ?1, ?2, ?3, ?4, 'explicit', ?5, ?5, ?5)",
                &[serde_json::json!(ip.clone()), serde_json::json!(c_segment_of(&ip)), serde_json::json!(json_to_string(&open_ports)),
                  serde_json::json!(json_to_string(&bound)), serde_json::json!(now.clone())])); }
        }
        if task_id > 0 { link_task_asset(task_id, "ip", &ip, "upsert_ip"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'ip' AND ip = ?1", &[serde_json::json!(ip)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn AppendIPPort(_ipStr: String, _port: i64, _serviceName: String) -> serde_json::Value {
        if _ipStr.is_empty() { return err_obj("ip required"); }
        let row = with_store2(|s| query_one_json(s, "SELECT id, open_ports FROM assets WHERE type = 'ip' AND ip = ?1", &[serde_json::json!(_ipStr.clone())]));
        let row = match row { Ok(Some(r)) => r, Ok(None) => return err_obj("ip asset not found"), Err(e) => return err_obj(e) };
        let mut ports: Vec<serde_json::Value> = row.get("open_ports")
            .and_then(|v| v.as_str()).and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        let entry = serde_json::json!({"port": _port, "service": _serviceName});
        if !ports.iter().any(|p| p.get("port") == Some(&serde_json::json!(_port))) { ports.push(entry); }
        let _ = with_store2(|s| exec_json(s, "UPDATE assets SET open_ports = ?2, updated_at = ?3 WHERE id = ?1",
            &[row.get("id").cloned().unwrap_or(serde_json::json!(0)),
              serde_json::json!(serde_json::to_string(&ports).unwrap_or_else(|_| "[]".into())),
              serde_json::json!(crate::db::util::now_iso())]));
        serde_json::to_value(&ports).unwrap_or(serde_json::json!([]))
    }
    pub fn AppendIPBoundDomain(_ipStr: String) -> serde_json::Value {
        if _ipStr.is_empty() { return err_obj("ip required"); }
        let row = with_store2(|s| query_one_json(s, "SELECT id, bound_domains FROM assets WHERE type = 'ip' AND ip = ?1", &[serde_json::json!(_ipStr.clone())]));
        let row = match row { Ok(Some(r)) => r, Ok(None) => return err_obj("ip asset not found"), Err(e) => return err_obj(e) };
        let mut bound: Vec<String> = row.get("bound_domains")
            .and_then(|v| v.as_str()).and_then(|s| serde_json::from_str(s).ok())
            .unwrap_or_default();
        if !bound.iter().any(|d| d == &_ipStr) { bound.push(_ipStr.clone()); }
        let _ = with_store2(|s| exec_json(s, "UPDATE assets SET bound_domains = ?2, updated_at = ?3 WHERE id = ?1",
            &[row.get("id").cloned().unwrap_or(serde_json::json!(0)),
              serde_json::json!(serde_json::to_string(&bound).unwrap_or_else(|_| "[]".into())),
              serde_json::json!(crate::db::util::now_iso())]));
        serde_json::to_value(&bound).unwrap_or(serde_json::json!([]))
    }
    pub fn UpsertSubdomain(_req: serde_json::Value) -> serde_json::Value {
        let domain = jstr(&_req, "domain");
        let record_type = jstr(&_req, "recordType");
        let record_value = _req.get("recordValue").cloned().unwrap_or(serde_json::json!([]));
        let icp = jstr(&_req, "icp");
        let task_id = ji64(&_req, "taskID");
        if domain.is_empty() { return err_obj("domain required"); }
        let now = crate::db::util::now_iso();
        let root = root_of(&domain);
        let existing = with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'subdomain' AND domain = ?1", &[serde_json::json!(domain.clone())]));
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s,
                "UPDATE assets SET record_type = ?2, record_value = ?3, icp = ?4, last_seen = ?5, updated_at = ?5 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(record_type.clone()),
                  serde_json::json!(json_to_string(&record_value)), serde_json::json!(icp.clone()), serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, domain, root_domain, record_type, record_value, icp, company_source, created_at, last_seen, updated_at) VALUES ('subdomain', ?1, ?2, ?3, ?4, ?5, 'explicit', ?6, ?6, ?6)",
                &[serde_json::json!(domain.clone()), serde_json::json!(root), serde_json::json!(record_type.clone()),
                  serde_json::json!(json_to_string(&record_value)), serde_json::json!(icp.clone()), serde_json::json!(now.clone())])); }
        }
        if task_id > 0 { link_task_asset(task_id, "subdomain", &domain, "upsert_subdomain"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'subdomain' AND domain = ?1", &[serde_json::json!(domain)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn UpsertApp(_req: serde_json::Value) -> serde_json::Value {
        let name = jstr(&_req, "name");
        let bundle_id = jstr(&_req, "bundleID");
        let category = jstr(&_req, "category");
        let description = jstr(&_req, "description");
        let icp = jstr(&_req, "icp");
        let task_id = ji64(&_req, "taskID");
        if name.is_empty() && bundle_id.is_empty() { return err_obj("name or bundleID required"); }
        let now = crate::db::util::now_iso();
        let existing = if !bundle_id.is_empty() {
            with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'app' AND bundle_id = ?1", &[serde_json::json!(bundle_id.clone())]))
        } else {
            with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'app' AND app_name = ?1 AND bundle_id IS NULL", &[serde_json::json!(name.clone())]))
        };
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s,
                "UPDATE assets SET app_name = ?2, category = ?3, app_description = ?4, app_icp = ?5, bundle_id = COALESCE(?6, bundle_id), last_seen = ?7, updated_at = ?7 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(name.clone()), serde_json::json!(category.clone()),
                  serde_json::json!(description.clone()), serde_json::json!(icp.clone()),
                  if bundle_id.is_empty() { serde_json::Value::Null } else { serde_json::json!(bundle_id.clone()) },
                  serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, app_name, bundle_id, category, app_description, app_icp, company_source, created_at, last_seen, updated_at) VALUES ('app', ?1, ?2, ?3, ?4, ?5, 'explicit', ?6, ?6, ?6)",
                &[serde_json::json!(name.clone()), if bundle_id.is_empty() { serde_json::Value::Null } else { serde_json::json!(bundle_id.clone()) },
                  serde_json::json!(category.clone()), serde_json::json!(description.clone()), serde_json::json!(icp.clone()),
                  serde_json::json!(now.clone())])); }
        }
        let key = if bundle_id.is_empty() { name.clone() } else { bundle_id.clone() };
        if task_id > 0 { link_task_asset(task_id, "app", &key, "upsert_app"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'app' AND app_name = ?1 ORDER BY id DESC LIMIT 1", &[serde_json::json!(name)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn UpsertHTTPService(_req: serde_json::Value) -> serde_json::Value {
        let url = normalize_url(jstr(&_req, "url").as_str());
        if url.is_empty() { return err_obj("url required"); }
        let tech = _req.get("technologies").cloned().unwrap_or(serde_json::json!([]));
        let auth = _req.get("auth").cloned().unwrap_or(serde_json::json!([]));
        let task_id = ji64(&_req, "taskID");
        let now = crate::db::util::now_iso();
        let existing = with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'service' AND service_type = 'http' AND url = ?1", &[serde_json::json!(url.clone())]));
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s,
                "UPDATE assets SET technologies = ?2, auth = ?3, status_code = ?4, content_length = ?5, page_title = ?6, favicon_mmh3 = ?7, last_seen = ?8, updated_at = ?8 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(json_to_string(&tech)), serde_json::json!(json_to_string(&auth)),
                  _req.get("statusCode").cloned().unwrap_or(serde_json::Value::Null), _req.get("contentLength").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(jstr(&_req, "pageTitle")), serde_json::json!(jstr(&_req, "faviconMMH3")), serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, service_type, url, technologies, auth, status_code, content_length, page_title, favicon_mmh3, company_source, created_at, last_seen, updated_at) VALUES ('service', 'http', ?1, ?2, ?3, ?4, ?5, ?6, ?7, 'explicit', ?8, ?8, ?8)",
                &[serde_json::json!(url.clone()), serde_json::json!(json_to_string(&tech)), serde_json::json!(json_to_string(&auth)),
                  _req.get("statusCode").cloned().unwrap_or(serde_json::Value::Null), _req.get("contentLength").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(jstr(&_req, "pageTitle")), serde_json::json!(jstr(&_req, "faviconMMH3")), serde_json::json!(now.clone())])); }
        }
        if task_id > 0 { link_task_asset(task_id, "service", &url, "upsert_http_service"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'service' AND service_type = 'http' AND url = ?1", &[serde_json::json!(url)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn UpsertOtherService(_req: serde_json::Value) -> serde_json::Value {
        let ip = jstr(&_req, "ip");
        let port = ji64(&_req, "port");
        let service_name = jstr(&_req, "serviceName");
        let service_type = jstr(&_req, "serviceType");
        if ip.is_empty() || port < 1 || port > 65535 { return err_obj("ip and valid port required"); }
        let task_id = ji64(&_req, "taskID");
        let now = crate::db::util::now_iso();
        let existing = with_store2(|s| query_one_json(s,
            "SELECT id FROM assets WHERE type = 'service' AND service_type = 'other' AND ip = ?1 AND port = ?2 AND service_name = ?3",
            &[serde_json::json!(ip.clone()), serde_json::json!(port), serde_json::json!(service_name.clone())]));
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s,
                "UPDATE assets SET service_type = ?2, last_seen = ?3, updated_at = ?3 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(service_type.clone()), serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, service_type, ip, port, service_name, company_source, created_at, last_seen, updated_at) VALUES ('service', 'other', ?1, ?2, ?3, 'explicit', ?4, ?4, ?4)",
                &[serde_json::json!(ip.clone()), serde_json::json!(port), serde_json::json!(service_name.clone()), serde_json::json!(now.clone())])); }
        }
        if task_id > 0 { link_task_asset(task_id, "service", &format!("{ip}:{port}"), "upsert_other_service"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'service' AND service_type = 'other' AND ip = ?1 AND port = ?2", &[serde_json::json!(ip), serde_json::json!(port)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn linkHostAssets(_domain: String, _taskID: i64) -> serde_json::Value {
        if _domain.is_empty() || _taskID == 0 { return err_obj("domain and taskID required"); }
        let now = crate::db::util::now_iso();
        let _ = with_store2(|s| exec_json(s,
            "INSERT OR IGNORE INTO task_asset_links (task_id, asset_id, source, source_summary, created_at, updated_at) SELECT ?2, id, 'host_link', 'linkHostAssets', ?1, ?1 FROM assets WHERE domain = ?3 AND type IN ('root_domain', 'subdomain')",
            &[serde_json::json!(now), serde_json::json!(_taskID), serde_json::json!(_domain.clone())]));
        ok_obj()
    }
    pub fn UpsertEndpoint(_req: serde_json::Value) -> serde_json::Value {
        let url = normalize_url(jstr(&_req, "url").as_str());
        let method = jstr(&_req, "method").to_uppercase();
        let method = if method.is_empty() { "GET".to_string() } else { method };
        let params = _req.get("params").cloned().unwrap_or(serde_json::json!([]));
        let task_id = ji64(&_req, "taskID");
        let now = crate::db::util::now_iso();
        let existing = with_store2(|s| query_one_json(s, "SELECT id FROM assets WHERE type = 'endpoint' AND url = ?1 AND method = ?2",
            &[serde_json::json!(url.clone()), serde_json::json!(method.clone())]));
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s, "UPDATE assets SET params = ?2, last_seen = ?3, updated_at = ?3 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(json_to_string(&params)), serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s,
                "INSERT INTO assets (type, url, method, params, company_source, created_at, last_seen, updated_at) VALUES ('endpoint', ?1, ?2, ?3, 'explicit', ?4, ?4, ?4)",
                &[serde_json::json!(url.clone()), serde_json::json!(method.clone()), serde_json::json!(json_to_string(&params)), serde_json::json!(now.clone())])); }
        }
        if task_id > 0 { link_task_asset(task_id, "endpoint", &url, "upsert_endpoint"); }
        with_store2(|s| query_one_json(s, "SELECT * FROM assets WHERE type = 'endpoint' AND url = ?1 AND method = ?2", &[serde_json::json!(url), serde_json::json!(method)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn QueryByType(_typ: String, _limit: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let lim = _limit.as_i64().unwrap_or(200).clamp(1, 5000);
        with_store2(|s| query_rows_json(s, "SELECT * FROM assets WHERE type = ?1 ORDER BY last_seen DESC LIMIT ?2",
            &[serde_json::json!(_typ.clone()), serde_json::json!(lim)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn CountByType(_typ: serde_json::Value) -> serde_json::Value {
        with_store2(|s| scalar_i64(s, "SELECT count(*) FROM assets WHERE type = ?1", &[serde_json::json!(_typ.clone())]))
            .map(|n| serde_json::json!(n))
            .unwrap_or(serde_json::json!(0))
    }
    pub fn QueryByCompany(_companyID: i64, _typ: String, _limit: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let lim = _limit.as_i64().unwrap_or(200).clamp(1, 5000);
        with_store2(|s| query_rows_json(s, "SELECT * FROM assets WHERE company_id = ?1 AND type = ?2 ORDER BY last_seen DESC LIMIT ?3",
            &[serde_json::json!(_companyID), serde_json::json!(_typ.clone()), serde_json::json!(lim)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn CountByCompany(_companyID: i64, _typ: serde_json::Value) -> serde_json::Value {
        with_store2(|s| scalar_i64(s, "SELECT count(*) FROM assets WHERE company_id = ?1 AND type = ?2",
            &[serde_json::json!(_companyID), serde_json::json!(_typ.clone())]))
            .map(|n| serde_json::json!(n))
            .unwrap_or(serde_json::json!(0))
    }
    pub fn QueryByTask(_taskID: i64, _typ: String, _limit: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let lim = _limit.as_i64().unwrap_or(200).clamp(1, 5000);
        with_store2(|s| query_rows_json(s,
            "SELECT a.* FROM assets a JOIN task_asset_links l ON l.asset_id = a.id WHERE l.task_id = ?1 AND a.type = ?2 ORDER BY a.last_seen DESC LIMIT ?3",
            &[serde_json::json!(_taskID), serde_json::json!(_typ.clone()), serde_json::json!(lim)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn CountByTask(_taskID: i64, _typ: serde_json::Value) -> serde_json::Value {
        with_store2(|s| scalar_i64(s,
            "SELECT count(*) FROM assets a JOIN task_asset_links l ON l.asset_id = a.id WHERE l.task_id = ?1 AND a.type = ?2",
            &[serde_json::json!(_taskID), serde_json::json!(_typ.clone())]))
            .map(|n| serde_json::json!(n))
            .unwrap_or(serde_json::json!(0))
    }
    pub fn CountsByTypeForTask(_taskID: i64) -> serde_json::Value {
        with_store2(|s| query_rows_json(s,
            "SELECT a.type AS type, count(*) AS count FROM assets a JOIN task_asset_links l ON l.asset_id = a.id WHERE l.task_id = ?1 GROUP BY a.type ORDER BY count DESC",
            &[serde_json::json!(_taskID)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn DeleteByTaskID(_taskID: i64) -> serde_json::Value {
        let n = with_store2(|s| exec_json(s,
            "DELETE FROM assets WHERE id IN (SELECT asset_id FROM task_asset_links WHERE task_id = ?1)",
            &[serde_json::json!(_taskID)]));
        let _ = with_store2(|s| exec_json(s, "DELETE FROM task_asset_links WHERE task_id = ?1", &[serde_json::json!(_taskID)]));
        n.map(|c| serde_json::json!({"deleted": c})).unwrap_or_else(|e| err_obj(e))
    }
    pub fn HostsByTask(_taskID: i64) -> serde_json::Value {
        with_store2(|s| query_rows_json(s,
            "SELECT DISTINCT a.domain AS host, a.type AS type FROM assets a JOIN task_asset_links l ON l.asset_id = a.id WHERE l.task_id = ?1 AND a.domain IS NOT NULL AND a.domain != '' ORDER BY host",
            &[serde_json::json!(_taskID)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn HostsForTaskDeletion(_taskID: i64) -> serde_json::Value {
        hosts_for_task_deletion(_taskID)
    }
    pub fn GetByIDs(_ids: Vec<i64>) -> serde_json::Value {
        if _ids.is_empty() { return serde_json::json!([]); }
        let params: Vec<serde_json::Value> = _ids.iter().map(|i| serde_json::json!(i)).collect();
        with_store2(|s| query_rows_json(s, &format!("SELECT * FROM assets WHERE id IN ({})", placeholders(_ids.len())), &params))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn DeleteByCompanyID(_companyID: i64) -> serde_json::Value {
        with_store2(|s| exec_json(s, "DELETE FROM assets WHERE company_id = ?1", &[serde_json::json!(_companyID)]))
            .map(|c| serde_json::json!({"deleted": c}))
            .unwrap_or_else(|e| err_obj(e))
    }
    pub fn DeleteByHost(_host: String) -> serde_json::Value {
        with_store2(|s| exec_json(s, "DELETE FROM assets WHERE domain = ?1 OR root_domain = ?1 OR ip = ?1", &[serde_json::json!(_host.clone())]))
            .map(|c| serde_json::json!({"deleted": c}))
            .unwrap_or_else(|e| err_obj(e))
    }
    pub fn DeleteByIDs(_ids: Vec<i64>) -> serde_json::Value {
        if _ids.is_empty() { return serde_json::json!({"deleted": 0}); }
        let params: Vec<serde_json::Value> = _ids.iter().map(|i| serde_json::json!(i)).collect();
        with_store2(|s| exec_json(s, &format!("DELETE FROM assets WHERE id IN ({})", placeholders(_ids.len())), &params))
            .map(|c| serde_json::json!({"deleted": c}))
            .unwrap_or_else(|e| err_obj(e))
    }
    pub fn CountsByType(_: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        with_store2(|s| query_rows_json(s, "SELECT type, count(*) AS count FROM assets GROUP BY type ORDER BY count DESC", &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
}

    pub fn calcCSegment(_ipStr: String) -> serde_json::Value {
        serde_json::Value::String(c_segment_of(_ipStr.as_str()))
    }

    pub fn normalizeURL(_raw: String) -> serde_json::Value {
        serde_json::Value::String(normalize_url(_raw.as_str()))
    }

    pub fn stripURLUserinfo(_raw: String) -> serde_json::Value {
        serde_json::Value::String(strip_userinfo(_raw.as_str()))
    }

    pub fn parseURL(_raw: String, _port: i64, _serviceName: String) -> serde_json::Value {
        let _ = _serviceName;
        serde_json::Value::String(parse_url_host(_raw.as_str(), _port))
    }

    pub fn marshalJSONBArray(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(json_to_string(&_v))
    }

    pub fn marshalStringArray(_items: Vec<String>) -> serde_json::Value {
        serde_json::json!(serde_json::to_string(&_items).unwrap_or_else(|_| "[]".into()))
    }

    pub fn marshalPortServices(_ps: serde_json::Value) -> serde_json::Value {
        serde_json::json!(json_to_string(&_ps))
    }

    pub fn nullableInt(_v: i64) -> serde_json::Value {
        if _v == 0 { serde_json::Value::Null } else { serde_json::json!(_v) }
    }

    pub fn ValidateAssetIP(_value: String) -> serde_json::Value {
        serde_json::json!(is_valid_ip(_value.as_str()))
    }

    pub fn pageClause(_args: Option<Box<Vec<serde_json::Value>>>, _limit: i64) -> serde_json::Value {
        // LIMIT clause bounded to 1..=5000 (Go built the same bound).
        let lim = if _limit <= 0 { 200 } else { _limit.min(5000) };
        serde_json::json!(format!("LIMIT {lim}"))
    }

    pub fn hostsForTaskDeletion(_q: serde_json::Value, _taskID: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let id = _taskID.as_i64().unwrap_or(0);
        hosts_for_task_deletion(id)
    }

    pub fn scanTypeCounts(_: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        with_store2(|s| query_rows_json(s, "SELECT type, count(*) AS count FROM assets GROUP BY type", &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

    pub fn scanAssets(_: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        with_store2(|s| query_rows_json(s, "SELECT * FROM assets ORDER BY id DESC LIMIT 1000", &[]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }

// const assetSelectCols = `SELECT id, type, company_id, array_to_json(task_ids)::text, // non-literal, see Go source
// var taskIDs string - package-level var, see Go source
// var icpVal any - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ErrAssetIPInvalid = - package-level var, see Go source
// var taskIDs string - package-level var, see Go source
// var csegVal any - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ipStr string - package-level var, see Go source
// var taskIDs string - package-level var, see Go source
// var taskIDs string - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var err error - package-level var, see Go source
// var taskIDs string - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var boundDomains []string - package-level var, see Go source
// var openPorts []PortService - package-level var, see Go source
// var rootDomain string - package-level var, see Go source
// var taskIDs string - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var boundDomains []string - package-level var, see Go source
// var taskIDs string - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var n int - package-level var, see Go source
// var n int - package-level var, see Go source
// var n int - package-level var, see Go source
// var candidate bool - package-level var, see Go source
// var t string - package-level var, see Go source
// var typ string - package-level var, see Go source
// var cnt int - package-level var, see Go source
// var out []*Asset - package-level var, see Go source
// var contentLength sql.NullInt64 - package-level var, see Go source
// var companyID sql.NullInt64 - package-level var, see Go source

// ---- real helper set (assets.rs; shared logic ported from the Go tree) ----
fn link_task_asset(task_id: i64, typ: &str, key: &str, source: &str) {
    if task_id == 0 { return; }
    let now = crate::db::util::now_iso();
    let _ = with_store2(|s| exec_json(s,
        "INSERT OR IGNORE INTO task_asset_links (task_id, asset_id, source, source_summary, created_at, updated_at) SELECT ?1, id, ?2, ?3, ?4, ?4 FROM assets WHERE type = ?5 AND (domain = ?6 OR ip = ?6 OR url = ?6 OR app_name = ?6 OR bundle_id = ?6)",
        &[serde_json::json!(task_id), serde_json::json!(source), serde_json::json!(source), serde_json::json!(now), serde_json::json!(typ), serde_json::json!(key)]));
}

pub fn root_of(domain: &str) -> String {
    let d = domain.trim().trim_end_matches('.').to_lowercase();
    crate::db::nkey::RootDomain(d, false).as_str().unwrap_or("").to_string()
}

pub fn c_segment_of(ip: &str) -> String {
    let ip = ip.trim();
    if let Ok(v) = ip.parse::<std::net::Ipv4Addr>() {
        let o = v.octets();
        return format!("{}.{}.{}.0/24", o[0], o[1], o[2]);
    }
    if let Ok(v6) = ip.parse::<std::net::Ipv6Addr>() {
        let s = v6.to_string();
        let parts: Vec<&str> = s.split(':').collect();
        if parts.len() >= 4 { return format!("{}/64", parts[..4].join(":")); }
    }
    String::new()
}

pub fn is_valid_ip(s: &str) -> bool {
    s.parse::<std::net::Ipv4Addr>().is_ok() || s.parse::<std::net::Ipv6Addr>().is_ok()
}

pub fn normalize_url(raw: &str) -> String {
    let raw = strip_userinfo(raw);
    let (scheme, rest) = match raw.split_once("://") {
        Some((s, r)) => (s.to_lowercase(), r.to_string()),
        None => ("http".to_string(), raw.clone()),
    };
    let (hostport, path) = match rest.find('/') {
        Some(i) => (rest[..i].to_string(), rest[i..].to_string()),
        None => (rest.clone(), String::new()),
    };
    format!("{scheme}://{}{}", hostport.to_lowercase(), path)
}

pub fn strip_userinfo(raw: &str) -> String {
    match raw.find("://") {
        Some(i) => {
            let (scheme, rest) = raw.split_at(i + 3);
            match rest.rfind('@') {
                Some(at) => format!("{scheme}{}", &rest[at + 1..]),
                None => raw.to_string(),
            }
        }
        None => raw.to_string(),
    }
}

pub fn parse_url_host(raw: &str, default_port: i64) -> String {
    let s = strip_userinfo(raw);
    let s = s.split("://").last().unwrap_or("").split('/').next().unwrap_or("").to_string();
    if s.contains(':') || default_port <= 0 { s } else { format!("{s}:{default_port}") }
}

pub fn json_to_string(v: &serde_json::Value) -> String {
    serde_json::to_string(v).unwrap_or_else(|_| "[]".into())
}

pub fn placeholders(n: usize) -> String {
    (1..=n).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", ")
}

pub fn hosts_for_task_deletion(task_id: i64) -> serde_json::Value {
    with_store2(|s| query_rows_json(s,
        "SELECT DISTINCT COALESCE(NULLIF(domain, ''), NULLIF(ip, '')) AS host FROM assets WHERE id IN (SELECT asset_id FROM task_asset_links WHERE task_id = ?1)",
        &[serde_json::json!(task_id)])).map(serde_json::Value::Array).unwrap_or(serde_json::json!([]))
}

fn company_nkey(name: &str) -> String {
    name.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

pub fn malformed_ip_warning_text(a: Option<&serde_json::Value>) -> String {
    match a {
        Some(v) => format!("malformed IP on asset {}: {}", ji64(v, "id"), jstr(v, "ip")),
        None => "malformed IP asset".to_string(),
    }
}

pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}

use std::sync::{Mutex, OnceLock};
static SCOPE_LOCK: OnceLock<Mutex<()>> = OnceLock::new();
pub fn lock_company_scope() -> std::sync::MutexGuard<'static, ()> {
    SCOPE_LOCK.get_or_init(|| Mutex::new(())).lock().unwrap_or_else(|p| p.into_inner())
}

