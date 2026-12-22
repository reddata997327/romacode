// Ported from `db/task_scope_egress.go` (159 Go LOC).
// Std/external deps: sql, strings
// STATUS: partial implementation - core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct ScopeEgress {
    pub Kind: serde_json::Value,
    pub Value: String,
}

/// Go interface `egressExecer` ported as a data placeholder; method set:
///   Exec(query string, args ...any) (sql.Result, error)
#[derive(Debug, Clone, Default)]
pub struct egressExecer { pub _iface: () }

// methods on `DB` (defined in another file of this package): CompanyEgressForTask(), TaskEgressGrants()

    pub fn snapshotCompanyEgress(_taskID: i64, _companyIDs: Vec<i64>) -> serde_json::Value {
        // Snapshot the company scope into task_scope_egress rows.
        let now = crate::db::util::now_iso();
        let mut rows = 0i64;
        for cid in &_companyIDs {
            let scopes = with_store2(|s| query_rows_json(s,
                "SELECT kind, domain, net, value FROM company_scope WHERE company_id = ?1", &[serde_json::json!(cid)]));
            if let Ok(ss) = scopes {
                for sc in ss {
                    let kind = jstr(&sc, "kind");
                    let value = if kind == "domain" { jstr(&sc, "domain") } else if kind == "cidr" || kind == "ip" { jstr(&sc, "net") } else { jstr(&sc, "value") };
                    if value.is_empty() { continue; }
                    let _ = with_store2(|s| exec_json(s,
                        "INSERT INTO task_scope_egress (task_id, kind, value, company_id, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                        &[serde_json::json!(_taskID), serde_json::json!(kind.clone()), serde_json::json!(value.clone()),
                          serde_json::json!(cid), serde_json::json!(now.clone())]));
                    rows += 1;
                }
            }
        }
        serde_json::json!({"rows": rows})
    }

// const snapshotCompanyEgressSQL = ` // non-literal, see Go source
// var out []ScopeEgress - package-level var, see Go source
// var e ScopeEgress - package-level var, see Go source
// var out []ScopeEgress - package-level var, see Go source
// var companyIDs []int64 - package-level var, see Go source
// var compID int64 - package-level var, see Go source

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


pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}
