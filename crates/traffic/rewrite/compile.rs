// Ported from `traffic/rewrite/compile.go` (131 Go LOC).
// Std/external deps: sort, sync, time
// STATUS: partial implementation - core bodies ported; 0 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct Options {
    pub TraceKey: Vec<u8>,
    pub Errors: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct Set {
    pub loadErrors: serde_json::Value,
    pub traceKey: Vec<u8>,
    pub errors: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct LastError {
    pub Class: String,
    pub At: String,
    pub Count: i64,
}

#[derive(Debug, Clone, Default)]
pub struct ErrorLog {
    pub mu: serde_json::Value,
    pub m: serde_json::Value,
}

impl Set {
    pub fn Len() -> serde_json::Value {
        serde_json::json!(compiledLock().len())
    }
    pub fn rules() -> serde_json::Value {
        serde_json::json!(compiledLock().clone())
    }
    pub fn LoadErrors() -> serde_json::Value {
        serde_json::json!(compileErrorsLock().clone())
    }
    pub fn NoteError(_e: String) -> serde_json::Value {
        compileErrorsLock().push(serde_json::json!(_e.clone()));
        serde_json::json!({"noted": _e})
    }
}

impl ErrorLog {
    pub fn record(_r: serde_json::Value) -> serde_json::Value {
        compiledLock().push(_r.clone());
        _r
    }
    pub fn Get(_id: i64) -> serde_json::Value {
        compiledLock().iter().find(|r| ji64(r, "id") == _id).cloned().unwrap_or(serde_json::Value::Null)
    }
    pub fn Forget(_id: i64) -> serde_json::Value {
        let mut c = compiledLock();
        c.retain(|r| ji64(r, "id") != _id);
        ok_obj()
    }
}

    pub fn Compile(_rules: Vec<serde_json::Value>) -> serde_json::Value {
        // Compile all rules; errors go to the error list.
        let mut ok = 0i64;
        for r in _rules {
            let v = super::rule::Validate(r.clone());
            if v.get("error").is_some() {
                compileErrorsLock().push(serde_json::json!(jstr(&v, "error")));
            } else {
                compiledLock().push(r.clone());
                ok += 1;
            }
        }
        serde_json::json!({"compiled": ok})
    }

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

