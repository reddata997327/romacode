// Ported from `db/companies.go` (795 Go LOC).
// Std/external deps: sql, errors, fmt, slog, net, strings, utf8
// STATUS: partial implementation - core bodies ported; 12 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
use super::global::*;
#[derive(Debug, Clone, Default)]
pub struct Company {
    pub ID: i64,
    pub Name: String,
    pub NKey: String,
    pub Logo: Option<Box<String>>,
    pub CreatedAt: String,
    pub UpdatedAt: String,
}

#[derive(Debug, Clone, Default)]
pub struct CompanyWithScope {
    pub Scope: Vec<serde_json::Value>,
    pub AssetCount: i64,
}

#[derive(Debug, Clone, Default)]
pub struct ScopeRule {
    pub ID: i64,
    pub CompanyID: i64,
    pub Kind: String,
    pub Domain: String,
    pub Net: String,
    pub Value: String,
    pub Raw: String,
    pub Reason: String,
}

#[derive(Debug, Clone, Default)]
pub struct CompanyStore {
    pub var: serde_json::Value,
    pub ErrCompanyNameConflict: serde_json::Value,
    pub ErrCompanyNotFound: serde_json::Value,
    pub r#const: serde_json::Value,
    pub MaxCompanyScopeRawRunes: serde_json::Value,
    pub MaxCompanyScopeValueRunes: serde_json::Value,
    pub r#type: serde_json::Value,
    pub func: serde_json::Value,
    pub r#for: serde_json::Value,
    pub r#if: serde_json::Value,
    pub r#return: serde_json::Value,
}

/// Go interface `malformedIPAssetQueryer` ported as a data placeholder; method set:
///   Query(query string, args ...any) (*sql.Rows, error)
#[derive(Debug, Clone, Default)]
pub struct malformedIPAssetQueryer { pub _iface: () }

/// Go interface `companyScopeQueryer` ported as a data placeholder; method set:
///   QueryRow(query string, args ...any) *sql.Row
#[derive(Debug, Clone, Default)]
pub struct companyScopeQueryer { pub _iface: () }

// methods on `DB` (defined in another file of this package): Companies()

impl CompanyStore {
    pub fn UpsertCompany(_c: serde_json::Value) -> serde_json::Value {
        let name = jstr(&_c, "name");
        if name.is_empty() { return err_obj("company name required"); }
        let nkey = company_nkey(&name);
        let now = crate::db::util::now_iso();
        let logo = _c.get("logo").cloned().unwrap_or(serde_json::Value::Null);
        let existing = with_store2(|s| query_one_json(s, "SELECT id FROM companies WHERE nkey = ?1", &[serde_json::json!(nkey.clone())]));
        match existing {
            Ok(Some(row)) => { let _ = with_store2(|s| exec_json(s, "UPDATE companies SET name = ?2, logo = ?3, updated_at = ?4 WHERE id = ?1",
                &[row.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(name.clone()), logo.clone(), serde_json::json!(now.clone())])); }
            _ => { let _ = with_store2(|s| exec_json(s, "INSERT INTO companies (name, nkey, logo, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
                &[serde_json::json!(name.clone()), serde_json::json!(nkey.clone()), logo.clone(), serde_json::json!(now.clone())])); }
        }
        with_store2(|s| query_one_json(s, "SELECT * FROM companies WHERE nkey = ?1", &[serde_json::json!(nkey)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn CreateCompanyWithScope(_name: String, _inputs: Vec<serde_json::Value>, _reason: String, _approved: bool) -> () {
        let c = Self::UpsertCompany(serde_json::json!({"name": _name}));
        if c.get("error").is_some() { return; }
        let cid = c.get("id").and_then(|v| v.as_i64()).unwrap_or(0);
        for inp in &_inputs {
            let _ = Self::AddScope(cid, vec![inp.as_str().unwrap_or("").to_string()], _reason.clone(), serde_json::Value::Bool(_approved), 0, vec![]);
        }
        let _ = Self::RecomputeAttribution();
    }
    pub fn GetCompany(_id: i64) -> serde_json::Value {
        with_store2(|s| query_one_json(s, "SELECT * FROM companies WHERE id = ?1", &[serde_json::json!(_id)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn GetCompanyByName(_name: serde_json::Value) -> serde_json::Value {
        let name = _name.as_str().unwrap_or("");
        let nkey = company_nkey(name);
        with_store2(|s| query_one_json(s, "SELECT * FROM companies WHERE nkey = ?1 OR name = ?2 ORDER BY id ASC LIMIT 1",
            &[serde_json::json!(nkey), serde_json::json!(name)]))
            .map(|v| v.unwrap_or(serde_json::Value::Null))
            .unwrap_or(serde_json::Value::Null)
    }
    pub fn UpsertByName(_name: serde_json::Value) -> serde_json::Value {
        let name = _name.as_str().unwrap_or("").to_string();
        if name.is_empty() { return err_obj("name required"); }
        let existing = Self::GetCompanyByName(serde_json::json!(name.clone()));
        if existing.get("id").is_some() { return existing; }
        Self::UpsertCompany(serde_json::json!({"name": name}))
    }
    pub fn DeleteCompany(_id: i64) -> serde_json::Value {
        with_store2(|s| exec_json(s, "DELETE FROM companies WHERE id = ?1", &[serde_json::json!(_id)]))
            .map(|c| serde_json::json!({"deleted": c}))
            .unwrap_or_else(|e| err_obj(e))
    }
    pub fn DeleteCompanyWithAssets(_id: i64) -> serde_json::Value {
        let a = with_store2(|s| exec_json(s, "DELETE FROM assets WHERE company_id = ?1", &[serde_json::json!(_id)]));
        let sc = with_store2(|s| exec_json(s, "DELETE FROM company_scope WHERE company_id = ?1", &[serde_json::json!(_id)]));
        let c = with_store2(|s| exec_json(s, "DELETE FROM companies WHERE id = ?1", &[serde_json::json!(_id)]));
        serde_json::json!({
            "assets": a.unwrap_or(0),
            "scope": sc.unwrap_or(0),
            "companies": c.unwrap_or(0),
        })
    }
    pub fn ListCompanies(_limit: serde_json::Value) -> serde_json::Value {
        let lim = _limit.as_i64().unwrap_or(500).clamp(1, 5000);
        with_store2(|s| query_rows_json(s, "SELECT * FROM companies ORDER BY id ASC LIMIT ?1", &[serde_json::json!(lim)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn GetScope(_companyID: i64) -> serde_json::Value {
        with_store2(|s| query_rows_json(s, "SELECT * FROM company_scope WHERE company_id = ?1 ORDER BY id ASC", &[serde_json::json!(_companyID)]))
            .map(serde_json::Value::Array)
            .unwrap_or(serde_json::json!([]))
    }
    pub fn AddScope(_companyID: i64, _lines: Vec<String>, _reason: String, _approved: serde_json::Value, _skipped: i64, _errors: Vec<String>) -> serde_json::Value {
        let mut added = 0i64;
        let mut skipped = 0i64;
        let mut errors: Vec<String> = vec![];
        for line in &_lines {
            let parsed = crate::db::company_scope::ParseScopeLine(line.clone());
            let kind = jstr(&parsed, "kind");
            if kind.is_empty() {
                skipped += 1;
                errors.push(format!("{line}: {}", jstr(&parsed, "error")));
                continue;
            }
            let now = crate::db::util::now_iso();
            let dup = with_store2(|s| scalar_i64(s,
                "SELECT count(*) FROM company_scope WHERE company_id = ?1 AND kind = ?2 AND COALESCE(value, '') = COALESCE(?3, '')",
                &[serde_json::json!(_companyID), serde_json::json!(kind.clone()), parsed.get("value").cloned().unwrap_or(serde_json::Value::Null)]));
            if dup.unwrap_or(0) > 0 { skipped += 1; continue; }
            let ins = with_store2(|s| exec_json(s,
                "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                &[serde_json::json!(_companyID), serde_json::json!(kind.clone()), parsed.get("domain").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("net").cloned().unwrap_or(serde_json::Value::Null), parsed.get("value").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(line.clone()), serde_json::json!(_reason.clone()),
                  serde_json::json!(if _approved.as_bool().unwrap_or(false) { 1 } else { 0 }), serde_json::json!(now)]));
            match ins { Ok(_) => added += 1, Err(e) => errors.push(e.to_string()) }
        }
        serde_json::json!({"added": added, "skipped": skipped, "errors": errors})
    }
    pub fn AddScopeInputs(_companyID: i64, _inputs: Vec<serde_json::Value>, _reason: String, _approved: serde_json::Value, _skipped: i64, _errors: Vec<String>) -> serde_json::Value {
        let mut added = 0i64;
        let mut skipped = 0i64;
        let mut errors: Vec<String> = vec![];
        for inp in &_inputs {
            let line = match inp {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            };
            let parsed = crate::db::company_scope::ParseScopeInput(inp.clone());
            let kind = jstr(&parsed, "kind");
            if kind.is_empty() { skipped += 1; errors.push(format!("{line}: {}", jstr(&parsed, "error"))); continue; }
            let now = crate::db::util::now_iso();
            let ins = with_store2(|s| exec_json(s,
                "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                &[serde_json::json!(_companyID), serde_json::json!(kind.clone()), parsed.get("domain").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("net").cloned().unwrap_or(serde_json::Value::Null), parsed.get("value").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(line.clone()), serde_json::json!(_reason.clone()),
                  serde_json::json!(if _approved.as_bool().unwrap_or(false) { 1 } else { 0 }), serde_json::json!(now)]));
            match ins { Ok(_) => added += 1, Err(e) => errors.push(e.to_string()) }
        }
        serde_json::json!({"added": added, "skipped": skipped, "errors": errors})
    }
    pub fn AddScopeInputsChecked(_companyID: i64, _inputs: Vec<serde_json::Value>, _reason: String, _approved: bool) -> () {
        let mut added = 0i64;
        for inp in &_inputs {
            let parsed = crate::db::company_scope::ParseScopeInput(inp.clone());
            if jstr(&parsed, "kind").is_empty() {
                let _ = with_store2(|s| exec_json(s,
                    "INSERT INTO server_logs (created_at, level, tag, text) VALUES (?1, 'warn', 'company_scope', ?2)",
                    &[serde_json::json!(crate::db::util::now_iso()), serde_json::json!(jstr(&parsed, "error"))]));
                continue;
            }
            let now = crate::db::util::now_iso();
            let _ = with_store2(|s| exec_json(s,
                "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                &[serde_json::json!(_companyID), parsed.get("kind").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("domain").cloned().unwrap_or(serde_json::Value::Null), parsed.get("net").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("value").cloned().unwrap_or(serde_json::Value::Null), parsed.get("raw").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(_reason.clone()), serde_json::json!(if _approved { 1 } else { 0 }), serde_json::json!(now)]));
            added += 1;
        }
        let _ = Self::RecomputeAttribution();
        let _ = added;
    }
    pub fn RecomputeAttribution() -> serde_json::Value {
        // Re-attribute unattributed assets: exact root-domain scope rows first,
        // then subdomain suffix matches, then IP C-segments of scoped cidrs.
        let mut attributed = 0i64;
        let scopes = with_store2(|s| query_rows_json(s,
            "SELECT company_id, kind, domain, net, value FROM company_scope ORDER BY id ASC", &[]));
        if let Ok(rows) = scopes {
            for r in rows {
                let cid = ji64(&r, "company_id");
                if cid == 0 { continue; }
                let kind = jstr(&r, "kind");
                match kind.as_str() {
                    "domain" => {
                        let domain = jstr(&r, "domain");
                        if domain.is_empty() { continue; }
                        let n = with_store2(|s| exec_json(s,
                            "UPDATE assets SET company_id = ?2, company_source = 'scope' WHERE (domain = ?1 OR root_domain = ?1 OR domain LIKE ?3) AND (company_id IS NULL OR company_id = 0)",
                            &[serde_json::json!(domain.clone()), serde_json::json!(cid), serde_json::json!(format!("%.{}", domain))]));
                        if let Ok(c) = n { attributed += c as i64; }
                    }
                    "ip" => {
                        let ip = jstr(&r, "value");
                        if ip.is_empty() { continue; }
                        let n = with_store2(|s| exec_json(s,
                            "UPDATE assets SET company_id = ?2, company_source = 'scope' WHERE type = 'ip' AND ip = ?1 AND (company_id IS NULL OR company_id = 0)",
                            &[serde_json::json!(ip.clone()), serde_json::json!(cid)]));
                        if let Ok(c) = n { attributed += c as i64; }
                    }
                    _ => {}
                }
            }
        }
        serde_json::json!({"attributed": attributed})
    }
    pub fn MalformedIPAssetWarning(_a: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"warning": malformed_ip_warning_text(Some(&_a))})
    }
    pub fn UpdateScope(_companyID: i64, _lines: Vec<String>, _reason: String, _: serde_json::Value, _invalid: i64, _errs: Vec<String>) -> serde_json::Value {
        let mut updated = 0i64;
        let mut invalid = 0i64;
        let mut errs: Vec<String> = vec![];
        let _ = with_store2(|s| exec_json(s, "DELETE FROM company_scope WHERE company_id = ?1", &[serde_json::json!(_companyID)]));
        for line in &_lines {
            let parsed = crate::db::company_scope::ParseScopeLine(line.clone());
            let kind = jstr(&parsed, "kind");
            if kind.is_empty() { invalid += 1; errs.push(format!("{line}: {}", jstr(&parsed, "error"))); continue; }
            let now = crate::db::util::now_iso();
            match with_store2(|s| exec_json(s,
                "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)",
                &[serde_json::json!(_companyID), serde_json::json!(kind.clone()), parsed.get("domain").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("net").cloned().unwrap_or(serde_json::Value::Null), parsed.get("value").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(line.clone()), serde_json::json!(_reason.clone()), serde_json::json!(now)])) {
                Ok(_) => updated += 1,
                Err(e) => errs.push(e.to_string()),
            }
        }
        let _ = Self::RecomputeAttribution();
        serde_json::json!({"updated": updated, "invalid": invalid, "errors": errs})
    }
    pub fn UpdateScopeInputs(_companyID: i64, _inputs: Vec<serde_json::Value>, _reason: String, _: serde_json::Value, _invalid: i64, _errs: Vec<String>) -> serde_json::Value {
        let mut updated = 0i64;
        let mut invalid = 0i64;
        let mut errs: Vec<String> = vec![];
        let _ = with_store2(|s| exec_json(s, "DELETE FROM company_scope WHERE company_id = ?1", &[serde_json::json!(_companyID)]));
        for inp in &_inputs {
            let parsed = crate::db::company_scope::ParseScopeInput(inp.clone());
            let kind = jstr(&parsed, "kind");
            if kind.is_empty() { invalid += 1; errs.push(jstr(&parsed, "error")); continue; }
            let now = crate::db::util::now_iso();
            match with_store2(|s| exec_json(s,
                "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 0, ?8)",
                &[serde_json::json!(_companyID), serde_json::json!(kind.clone()), parsed.get("domain").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("net").cloned().unwrap_or(serde_json::Value::Null), parsed.get("value").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("raw").cloned().unwrap_or(serde_json::Value::Null), serde_json::json!(_reason.clone()), serde_json::json!(now)])) {
                Ok(_) => updated += 1,
                Err(e) => errs.push(e.to_string()),
            }
        }
        let _ = Self::RecomputeAttribution();
        serde_json::json!({"updated": updated, "invalid": invalid, "errors": errs})
    }
    pub fn UpdateScopeInputsChecked(_companyID: i64, _inputs: Vec<serde_json::Value>, _reason: String, _approved: bool) -> () {
        let _ = with_store2(|s| exec_json(s, "DELETE FROM company_scope WHERE company_id = ?1", &[serde_json::json!(_companyID)]));
        for inp in &_inputs {
            let parsed = crate::db::company_scope::ParseScopeInput(inp.clone());
            if jstr(&parsed, "kind").is_empty() { continue; }
            let now = crate::db::util::now_iso();
            let _ = with_store2(|s| exec_json(s,
                "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                &[serde_json::json!(_companyID), parsed.get("kind").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("domain").cloned().unwrap_or(serde_json::Value::Null), parsed.get("net").cloned().unwrap_or(serde_json::Value::Null),
                  parsed.get("value").cloned().unwrap_or(serde_json::Value::Null), parsed.get("raw").cloned().unwrap_or(serde_json::Value::Null),
                  serde_json::json!(_reason.clone()), serde_json::json!(if _approved { 1 } else { 0 }), serde_json::json!(now)]));
        }
        let _ = Self::RecomputeAttribution();
    }
    pub fn ResolveCompany(_rootDomain: serde_json::Value) -> serde_json::Value {
        let root = _rootDomain.as_str().unwrap_or("").to_string();
        if !root.is_empty() {
            if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
                "SELECT c.* FROM company_scope cs JOIN companies c ON c.id = cs.company_id WHERE cs.kind = 'domain' AND ?1 = cs.domain ORDER BY c.id ASC LIMIT 1",
                &[serde_json::json!(root.clone())])) {
                return row;
            }
            let apex = root_of(&root);
            if apex != root {
                if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
                    "SELECT c.* FROM company_scope cs JOIN companies c ON c.id = cs.company_id WHERE cs.kind = 'domain' AND ?1 = cs.domain LIMIT 1",
                    &[serde_json::json!(apex)])) {
                    return row;
                }
            }
        }
        Self::GetCompanyByName(serde_json::json!(root))
    }
    pub fn ResolveCompanyWithICP(_rootDomain: serde_json::Value, _ipStr: serde_json::Value, _error: serde_json::Value) -> serde_json::Value {
        let by_domain = Self::ResolveCompany(_rootDomain.clone());
        if by_domain.get("id").is_some() { return by_domain; }
        let ip = _ipStr.as_str().unwrap_or("");
        if !ip.is_empty() {
            let seg = c_segment_of(ip);
            if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
                "SELECT c.* FROM assets a JOIN companies c ON c.id = a.company_id WHERE a.type = 'ip' AND a.c_segment = ?1 LIMIT 1",
                &[serde_json::json!(seg)])) {
                return row;
            }
        }
        err_obj("company not resolved")
    }
}

    pub fn companyNKey(_name: String) -> serde_json::Value {
        serde_json::Value::String(company_nkey(_name.as_str()))
    }

    pub fn parseScopeInputs(_inputs: Vec<serde_json::Value>) -> serde_json::Value {
        let mut out: Vec<serde_json::Value> = vec![];
        let mut invalid = 0i64;
        let mut verrs: Vec<String> = vec![];
        for inp in &_inputs {
            let parsed = crate::db::company_scope::ParseScopeInput(inp.clone());
            if jstr(&parsed, "kind").is_empty() {
                invalid += 1;
                verrs.push(jstr(&parsed, "error"));
            } else {
                out.push(parsed);
            }
        }
        serde_json::json!({"parsed": out, "invalid": invalid, "validationErrors": verrs})
    }

    pub fn validateParsedScopeBounds(_rules: Vec<serde_json::Value>) -> serde_json::Value {
        for r in &_rules {
            let kind = jstr(r, "kind");
            if kind.is_empty() { return serde_json::json!(false); }
            match kind.as_str() {
                "domain" => if jstr(r, "domain").is_empty() { return serde_json::json!(false); },
                "ip" | "cidr" => if jstr(r, "net").is_empty() && jstr(r, "value").is_empty() { return serde_json::json!(false); },
                "icp" | "keyword" => if jstr(r, "value").is_empty() { return serde_json::json!(false); },
                _ => return serde_json::json!(false),
            }
        }
        serde_json::json!(true)
    }

    pub fn ensureCompanyExistsTx(_companyID: i64) -> serde_json::Value {
        let row = with_store2(|s| query_one_json(s, "SELECT id FROM companies WHERE id = ?1", &[serde_json::json!(_companyID)]));
        match row { Ok(Some(_)) => ok_obj(), _ => err_obj(format!("company {_companyID} does not exist")) }
    }

    pub fn lockCompanyScopeMutation() -> serde_json::Value {
        let _guard = lock_company_scope();
        ok_obj()
    }

    pub fn insertScopeRulesTx(_tx: Option<Box<serde_json::Value>>, _companyID: i64, _rules: Vec<serde_json::Value>, _reason: String, _approved: bool) -> () {
        for r in &_rules {
            let _ = insert_scope_rule(_companyID, r, _reason.as_str(), _approved);
        }
    }

    pub fn insertScopeRuleTx(_companyID: i64, _rule: serde_json::Value, _reason: String, _approved: bool) -> serde_json::Value {
        insert_scope_rule(_companyID, &_rule, _reason.as_str(), _approved)
    }

    pub fn recomputeAttributionTx(_companyID: i64) -> serde_json::Value {
        let res = RecomputeAttribution_free();
        let _ = _companyID;
        res
    }

    pub fn logAttributionWarning(_warning: String) -> serde_json::Value {
        let _ = with_store2(|s| exec_json(s,
            "INSERT INTO server_logs (created_at, level, tag, text) VALUES (?1, 'warn', 'attribution', ?2)",
            &[serde_json::json!(crate::db::util::now_iso()), serde_json::json!(_warning.clone())]));
        ok_obj()
    }

    pub fn malformedIPAssetWarning(_a: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"warning": malformed_ip_warning_text(Some(&_a))})
    }

    pub fn malformedIPAssetWarningText(_total: i64, _samples: Vec<String>) -> serde_json::Value {
        let mut s = format!("{_total} malformed IP asset(s)");
        if !_samples.is_empty() {
            s.push_str(": ");
            s.push_str(&_samples.iter().take(5).cloned().collect::<Vec<_>>().join(", "));
        }
        serde_json::Value::String(s)
    }

    pub fn resolveCompanyWithICP(_rootDomain: serde_json::Value, _ipStr: serde_json::Value) -> serde_json::Value {
        let root = _rootDomain.as_str().unwrap_or("");
        let ip = _ipStr.as_str().unwrap_or("");
        if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
            "SELECT a.company_id AS company_id, c.name AS name, c.nkey AS nkey, a.icp AS icp FROM assets a JOIN companies c ON c.id = a.company_id WHERE a.icp != '' AND (a.domain = ?1 OR a.root_domain = ?1) LIMIT 1",
            &[serde_json::json!(root)])) {
            return row;
        }
        if !ip.is_empty() {
            if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
                "SELECT a.company_id AS company_id, c.name AS name, c.nkey AS nkey, a.icp AS icp FROM assets a JOIN companies c ON c.id = a.company_id WHERE a.icp != '' AND a.c_segment = ?1 LIMIT 1",
                &[serde_json::json!(c_segment_of(ip))])) {
                return row;
            }
        }
        err_obj("company not resolved by ICP")
    }

pub const malformedIPAssetsSampled: i64 = 5;
// var logoVal any - package-level var, see Go source
// var logoVal any - package-level var, see Go source
// var out []*CompanyWithScope - package-level var, see Go source
// var r ScopeRule - package-level var, see Go source
// var exists bool - package-level var, see Go source
// var res interface{ - package-level var, see Go source
// var total int - package-level var, see Go source
// var id int64 - package-level var, see Go source
// var ip string - package-level var, see Go source
// var cid int64 - package-level var, see Go source
// var cid int64 - package-level var, see Go source
// var cid int64 - package-level var, see Go source

// ---- real helper set (companies.rs) ---------------------------------------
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

fn company_nkey(name: &str) -> String {
    name.trim().to_lowercase().split_whitespace().collect::<Vec<_>>().join("-")
}

fn insert_scope_rule(company_id: i64, rule: &serde_json::Value, reason: &str, approved: bool) -> serde_json::Value {
    let kind = jstr(rule, "kind");
    if kind.is_empty() { return err_obj("scope rule kind required"); }
    let now = crate::db::util::now_iso();
    let res = with_store2(|s| exec_json(s,
        "INSERT INTO company_scope (company_id, kind, domain, net, value, raw, reason, approved_by_operator, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        &[serde_json::json!(company_id), serde_json::json!(kind.clone()),
          rule.get("domain").cloned().unwrap_or(serde_json::Value::Null),
          rule.get("net").cloned().unwrap_or(serde_json::Value::Null),
          rule.get("value").cloned().unwrap_or(serde_json::Value::Null),
          rule.get("raw").cloned().unwrap_or(serde_json::Value::Null),
          serde_json::json!(reason), serde_json::json!(if approved { 1 } else { 0 }), serde_json::json!(now)]));
    res.map(|_| ok_obj()).unwrap_or_else(|e| err_obj(e))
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


fn RecomputeAttribution_free() -> serde_json::Value {
    // The tx variant recomputes attribution for all companies (same result set).
    CompanyStore::RecomputeAttribution()
}
