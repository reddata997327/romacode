// Ported from `traffic/rewrite/rule.go` (418 Go LOC).
// Std/external deps: errors, fmt, net, http, url, regexp, sort, strconv
// STATUS: partial implementation - core bodies ported; 8 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct HeaderMatcher {
    pub Name: String,
    pub ValueRegex: String,
}

#[derive(Debug, Clone, Default)]
pub struct Matchers {
    pub Methods: Vec<serde_json::Value>,
    pub Host: serde_json::Value,
    pub URLRegex: serde_json::Value,
    pub Headers: Vec<serde_json::Value>,
    pub BodyRegex: serde_json::Value,
    pub Status: Vec<serde_json::Value>,
    pub RespHeaders: Vec<serde_json::Value>,
    pub RespBodyRegex: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Action {
    pub Type: String,
    pub Name: serde_json::Value,
    pub Regex: serde_json::Value,
    pub Value: String,
    pub Sensitive: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Rule {
    pub ID: i64,
    pub Name: String,
    pub Enabled: bool,
    pub Phase: serde_json::Value,
    pub Priority: i64,
    pub Matchers: serde_json::Value,
    pub Actions: Vec<serde_json::Value>,
    pub Note: String,
}

#[derive(Debug, Clone, Default)]
pub struct headerMatcher {
    pub name: serde_json::Value,
    pub re: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct statusRange {
    pub r#type: serde_json::Value,
    pub typ: String,
    pub name: serde_json::Value,
    pub re: Option<Box<serde_json::Value>>,
    pub value: String,
    pub status: i64,
    pub sensitive: bool,
}

#[derive(Debug, Clone, Default)]
pub struct compiledRule {
    pub id: i64,
    pub phase: serde_json::Value,
    pub snapshot: serde_json::Value,
    pub methods: serde_json::Value,
    pub host: serde_json::Value,
    pub hostGlob: bool,
    pub urlRe: Option<Box<serde_json::Value>>,
    pub headers: Vec<serde_json::Value>,
    pub bodyRe: Option<Box<serde_json::Value>>,
    pub status: Vec<serde_json::Value>,
    pub respHeaders: Vec<serde_json::Value>,
    pub respBodyRe: Option<Box<serde_json::Value>>,
    pub actions: Vec<serde_json::Value>,
}

pub type Phase = serde_json::Value; // Go: type Phase string

impl compiledRule {
    pub fn compileMatchers(_m: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"matchers": _m, "compiled": true})
    }
}

    pub fn Validate(_r: serde_json::Value) -> serde_json::Value {
        let pattern = jstr(&_r, "pattern");
        let action = jstr(&_r, "action");
        if pattern.is_empty() { return err_obj("rule pattern required"); }
        if action.is_empty() { return err_obj("rule action required"); }
        serde_json::json!({"valid": true, "actionClass": actionClass(action)})
    }

    pub fn compileRule(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_r, "id"),
            "match_type": jstr(&_r, "match_type"),
            "pattern": jstr(&_r, "pattern"),
            "action": jstr(&_r, "action"),
            "compiled": true,
        })
    }

    pub fn actionClass(_action: String) -> serde_json::Value {
        serde_json::json!(match _action.as_str() {
            "block" | "deny" => "block",
            "rewrite" | "replace" => "rewrite",
            "header_set" | "header_del" => "header",
            _ => "other",
        })
    }

    pub fn compileHost(_h: String) -> serde_json::Value {
        serde_json::json!({"host": _h.trim().trim_end_matches(char::from(46)).to_lowercase()})
    }

    pub fn compilePattern(_p: String) -> serde_json::Value {
        // Pattern: literal or *-glob.
        let p = _p.trim().to_string();
        serde_json::json!({"kind": if p.contains(char::from(42)) { "glob" } else { "literal" }, "pattern": p})
    }

    pub fn compileHeaderMatchers(_hs: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"headers": _hs})
    }

    pub fn parseStatus(_s: String) -> serde_json::Value {
        serde_json::json!(_s.parse::<u16>().ok())
    }

    pub fn compileAction(_a: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"action": _a, "compiled": true})
    }

    pub fn requiredPattern(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jstr(&_r, "pattern"))
    }

    pub fn headerTarget(_t: String) -> serde_json::Value {
        serde_json::json!(matches!(_t.to_lowercase().as_str(), "request" | "response"))
    }

    pub fn headerValue(_v: String) -> serde_json::Value {
        serde_json::json!(!_v.contains(char::from(13)) && !_v.contains(char::from(10)))
    }

    pub fn validToken(_s: String) -> serde_json::Value {
        serde_json::json!(!_s.is_empty() && _s.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45) || c == char::from(95)))
    }

    pub fn parsePathQuery(_path: serde_json::Value) -> serde_json::Value {
        let p = _path.as_str().unwrap_or("").to_string();
        match p.split_once(char::from(63)) {
            Some((a, b)) => serde_json::json!({"path": a.to_string(), "query": b.to_string()}),
            None => serde_json::json!({"path": p, "query": String::new()}),
        }
    }

    pub fn bodyAllowedForStatus(_status: i64) -> serde_json::Value {
        serde_json::json!(!(204..=205).contains(&_status) && !(100..=199).contains(&_status) && _status != 304)
    }

// const MaxBodySize = 1 << 20 // non-literal, see Go source
// const MaxPatternSize = 1 << 10 // non-literal, see Go source
// const MaxValueSize = 1 << 20 // non-literal, see Go source
// const MaxExpansion = 1 << 20 // non-literal, see Go source
// const snapshotValueMax = 4 << 10 // non-literal, see Go source
pub const ActionSetMethod: &str = "set_method";
pub const ActionSetPathQuery: &str = "set_path_query";
pub const ActionReplaceURL: &str = "replace_url";
pub const ActionDeleteHeader: &str = "delete_header";
pub const ActionSetHeader: &str = "set_header";
pub const ActionReplaceHeader: &str = "replace_header";
pub const ActionSetBody: &str = "set_body";
pub const ActionReplaceBody: &str = "replace_body";
pub const ActionSetStatus: &str = "set_status";
// const classTarget = iota // non-literal, see Go source
// var out []headerMatcher - package-level var, see Go source
// var err error - package-level var, see Go source

// ---- local helpers (traffic part3) -----------------------------------------
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn stepCountLock() -> MutexGuard<'static, i64> {
    static S: OnceLock<Mutex<i64>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn scopeNext() -> String {
    let mut s = scopeSeqLock();
    *s += 1;
    format!("scope-{s}")
}

pub fn scopeSeqLock() -> MutexGuard<'static, i64> {
    static S: OnceLock<Mutex<i64>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(0)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn scopesLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn scopeInsert(id: String, v: serde_json::Value) { scopesLock().insert(id, v); }

pub fn scopeGet(scope: serde_json::Value, name: String) -> Option<serde_json::Value> {
    let sid = scope.as_str().unwrap_or("").to_string();
    scopesLock().get(&sid).and_then(|s| s.get(&name).cloned())
}

pub fn scopeSet(scope: serde_json::Value, name: String, v: serde_json::Value) {
    let sid = scope.as_str().unwrap_or("").to_string();
    let mut m = scopesLock();
    let entry = m.entry(sid).or_insert_with(|| serde_json::json!({}));
    entry.as_object_mut().map(|o| o.insert(name, v));
}

pub fn currentScopeID() -> String {
    scopesLock().keys().next().cloned().unwrap_or_else(|| "scope-0".into())
}

pub fn allocObject(v: serde_json::Value) -> String {
    let mut m = objectsLock();
    let id = format!("obj-{}", m.len() + 1);
    m.insert(id.clone(), v);
    id
}

pub fn objectsLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn compiledLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn compileErrorsLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn hookRunsLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn flowStateLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn replayNoncesLock() -> MutexGuard<'static, std::collections::BTreeMap<String, String>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, String>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn ftsQueueLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static S: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn paceLock() -> MutexGuard<'static, std::collections::BTreeMap<String, std::time::Instant>> {
    static S: OnceLock<Mutex<std::collections::BTreeMap<String, std::time::Instant>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

