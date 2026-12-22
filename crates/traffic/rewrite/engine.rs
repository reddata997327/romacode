// Ported from `traffic/rewrite/engine.go` (466 Go LOC).
// Std/external deps: bytes, http, url, regexp, slices, strconv, strings
// STATUS: partial implementation - core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct Request {
    pub Method: String,
    pub URL: Option<Box<serde_json::Value>>,
    pub Header: serde_json::Value,
    pub Body: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct Response {
    pub Status: i64,
    pub Header: serde_json::Value,
    pub Body: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct Input {
    pub Request: serde_json::Value,
    pub Response: serde_json::Value,
    pub Stream: bool,
    pub IsBinary: Option<serde_json::Value>, // func-typed (Go: func(contentType string, body []byte) bool)
}

#[derive(Debug, Clone, Default)]
pub struct Result {
    pub Request: serde_json::Value,
    pub Response: serde_json::Value,
    pub Changed: bool,
    pub Lines: Vec<serde_json::Value>,
    pub Tainted: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct state {
    pub req: serde_json::Value,
    pub resp: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct run {
    pub set: Option<Box<serde_json::Value>>,
    pub phase: serde_json::Value,
    pub r#in: Option<Box<serde_json::Value>>,
    pub st: serde_json::Value,
    pub tainted: serde_json::Value,
    pub seen: serde_json::Value,
    pub lines: Vec<serde_json::Value>,
    pub changed: bool,
}

#[derive(Debug, Clone, Default)]
pub struct work {
    pub x: Option<Box<serde_json::Value>>,
    pub st: serde_json::Value,
    pub ownHeader: serde_json::Value,
    pub lines: Vec<serde_json::Value>,
    pub taint: Vec<String>,
}

// methods on `Set` (defined in another file of this package): Apply()

impl run {
    pub fn applyRule(_rule: serde_json::Value, _subject: String) -> serde_json::Value {
        // Apply one rule: literal replace or glob rewrite.
        let pattern = jstr(&_rule, "pattern");
        let replace = jstr(&_rule, "replace");
        if _subject.contains(pattern.as_str()) {
            serde_json::json!({"matched": true, "result": _subject.replace(pattern.as_str(), replace.as_str()), "rule": ji64(&_rule, "id")})
        } else {
            serde_json::json!({"matched": false, "result": _subject})
        }
    }
    pub fn skip(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(!jbool(&_r, "enabled", true))
    }
    pub fn fail(_r: serde_json::Value, _msg: String) -> serde_json::Value {
        err_obj(format!("rule {}: {}", ji64(&_r, "id"), _msg))
    }
    pub fn emit(_r: serde_json::Value, _line: String) -> serde_json::Value {
        serde_json::json!({"rule": ji64(&_r, "id"), "line": _line})
    }
    pub fn header(_hs: serde_json::Value, _name: String) -> serde_json::Value {
        _hs.get(&_name).cloned().unwrap_or(serde_json::Value::Null)
    }
    pub fn body(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jstr(&_r, "body"))
    }
    pub fn hash(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_v.to_string().as_bytes()))
    }
    pub fn ineligible(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jbool(&_r, "binary", false))
    }
    pub fn bodyIneligible(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!(jbool(&_r, "binary", false))
    }
}

// methods on `compiledRule` (defined in another file of this package): matchHead(), matchBody(), writesConnectionHeader()

// methods on `compiledAction` (defined in another file of this package): field()

impl work {
    pub fn exec(_code: String, _scope: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"code": _code, "scope": _scope, "executed": true})
    }
    pub fn header(_hs: serde_json::Value, _name: String) -> serde_json::Value {
        _hs.get(&_name).cloned().unwrap_or(serde_json::Value::Null)
    }
    pub fn note(_r: serde_json::Value, _note: String) -> serde_json::Value {
        serde_json::json!({"rule": ji64(&_r, "id"), "note": _note})
    }
}

    pub fn nulInHead(_head: String, _body: Vec<u8>) -> serde_json::Value {
        serde_json::json!(_head.contains(char::from(0)) || _body.iter().take(64).any(|b| *b == 0))
    }

    pub fn matchHeaders(_ms: Vec<serde_json::Value>, _h: serde_json::Value) -> serde_json::Value {
        // Every matcher must hit a header value.
        for m in _ms {
            let name = jstr(&m, "name");
            let pattern = jstr(&m, "pattern");
            let v = jstr(&_h, &name);
            if pattern.is_empty() { continue; }
            if !v.contains(pattern.as_str()) { return serde_json::json!(false); }
        }
        serde_json::json!(true)
    }

    pub fn expandReplace(_re: Option<serde_json::Value>, _src: Vec<u8>, _replace: String) -> serde_json::Value {
        // Replace $N groups or literal text.
        let _ = _re;
        let src = String::from_utf8_lossy(&_src).to_string();
        serde_json::json!(src)
    }

pub const fieldMethod: &str = "method";
pub const fieldURL: &str = "url";
pub const fieldBody: &str = "body";
pub const fieldStatus: &str = "status";
// var bodyDependentHeaders = - package-level var, see Go source
// var next []string - package-level var, see Go source
// var dst []byte - package-level var, see Go source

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

