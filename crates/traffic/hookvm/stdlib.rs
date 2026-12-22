// Ported from `traffic/hookvm/stdlib.go` (284 Go LOC).
// Std/external deps: bytes, hmac, sha256, base64, hex, json, errors, url
// STATUS: partial implementation - core bodies ported; 3 item(s) simplified or omitted (see `see Go source` notes in body).

// methods on `vm` (defined in another file of this package): checkRepeat(), callPkg()

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
    pub fn replacedLen(_before: String, _after: String) -> serde_json::Value {
        serde_json::json!(_after.len() as i64 - _before.len() as i64)
    }

// const regexpCompileCost = 32 << 10 // non-literal, see Go source
// var est int64 - package-level var, see Go source
// var dst any - package-level var, see Go source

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

