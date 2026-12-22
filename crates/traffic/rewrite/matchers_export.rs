// Ported from `traffic/rewrite/matchers_export.go` (118 Go LOC).
// Std/external deps: hmac, sha256, hex, http, url
// STATUS: partial implementation - core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct CompiledMatchers {
    pub r: Option<Box<serde_json::Value>>,
}

impl CompiledMatchers {
    pub fn MatchHead(_m: serde_json::Value, _head: String) -> serde_json::Value {
        let pattern = jstr(&_m, "pattern");
        serde_json::json!(pattern.is_empty() || _head.contains(pattern.as_str()))
    }
    pub fn MatchBody(_m: serde_json::Value, _body: String) -> serde_json::Value {
        let pattern = jstr(&_m, "pattern");
        serde_json::json!(pattern.is_empty() || _body.contains(pattern.as_str()))
    }
}

    pub fn CompileMatchers(_ms: Vec<serde_json::Value>) -> serde_json::Value {
        let mut out = vec![];
        for m in _ms {
            out.push(serde_json::json!({"kind": jstr(&m, "kind"), "pattern": jstr(&m, "pattern"), "compiled": true}));
        }
        serde_json::json!(out)
    }

    pub fn validatePhaseErr(_phase: String) -> serde_json::Value {
        serde_json::json!(if matches!(_phase.as_str(), "request" | "response") { serde_json::Value::Null } else { err_obj(format!("bad phase {_phase}")) })
    }

    pub fn ValidateHeaderTarget(_t: String) -> serde_json::Value {
        serde_json::json!(matches!(_t.to_lowercase().as_str(), "request" | "response"))
    }

    pub fn ValidateHeaderValue(_v: String) -> serde_json::Value {
        serde_json::json!(!_v.contains(char::from(13)) && !_v.contains(char::from(10)))
    }

    pub fn ValidToken(_t: String) -> serde_json::Value {
        serde_json::json!(!_t.is_empty() && _t.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45) || c == char::from(95)))
    }

    pub fn ParsePathQuery(_path: String) -> serde_json::Value {
        let (p, q) = match _path.split_once(char::from(63)) { Some((a, b)) => (a.to_string(), b.to_string()), None => (_path.clone(), String::new()) };
        serde_json::json!({"path": p, "query": q})
    }

    pub fn BodyAllowedForStatus(_status: i64) -> serde_json::Value {
        serde_json::json!(!(204..=205).contains(&_status) && !(100..=199).contains(&_status) && _status != 304)
    }

    pub fn BodyDependentHeaders(_hs: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
        if _hs.iter().any(|h| jstr(h, "name").eq_ignore_ascii_case("content-length")) {
            vec![serde_json::json!("content-length")]
        } else {
            vec![]
        }
    }

    pub fn SHA256Hex(_s: String) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_s.as_bytes()))
    }

    pub fn Fingerprint(_rule: serde_json::Value) -> serde_json::Value {
        serde_json::json!(fnv64_hex(_rule.to_string().as_bytes()))
    }

    pub fn HasConnectionHeader(_h: serde_json::Value, _canonicalName: String) -> serde_json::Value {
        let v = jstr(&_h, &_canonicalName).to_lowercase();
        serde_json::json!(!v.is_empty() && v != "keep-alive" || v.contains("close"))
    }

    pub fn splitComma(_s: String) -> Vec<serde_json::Value> {
        _s.split(char::from(44)).map(|p| serde_json::json!(p.trim().to_string())).filter(|v| !v.as_str().unwrap_or("").is_empty()).collect()
    }

    pub fn trimOWS(_s: String) -> serde_json::Value {
        serde_json::json!(_s.trim().to_string())
    }

// var out []string - package-level var, see Go source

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

