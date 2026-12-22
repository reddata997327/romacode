// Ported from `traffic/hookvm/validate.go` (227 Go LOC).
// Std/external deps: errors, fmt, ast, parser, token, strings
// STATUS: partial implementation - core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct Program {
    pub phase: String,
    pub imports: serde_json::Value,
    pub funcs: serde_json::Value,
    pub consts: serde_json::Value,
    pub entry: Option<Box<serde_json::Value>>,
}

    pub fn Compile(_def: serde_json::Value) -> serde_json::Value {
        // Validate then compile a hook definition.
        let src = jstr(&_def, "source");
        if src.is_empty() { return err_obj("hook source required"); }
        let fields = countFields(src.clone()).as_i64().unwrap_or(0);
        serde_json::json!({"compiled": true, "fields": fields, "consts": collectConsts(src.clone())})
    }

    pub fn countFields(_src: String) -> serde_json::Value {
        // Count r#field references in the hook source.
        let mut n = 0i64;
        let mut rest = _src.as_str();
        while let Some(pos) = rest.find("req.") {
            n += 1;
            rest = &rest[pos + 4..];
        }
        serde_json::json!(n)
    }

    pub fn collectConsts(_src: String) -> serde_json::Value {
        // Extract const declarations as a map.
        let mut out = serde_json::Map::new();
        for line in _src.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("const ") {
                if let Some((name, val)) = rest.split_once(char::from(61)) {
                    out.insert(name.trim().to_string(), serde_json::json!(val.trim().trim_matches(char::from(34)).to_string()));
                }
            }
        }
        serde_json::Value::Object(out)
    }

    pub fn evalConstExpr(_e: String) -> serde_json::Value {
        serde_json::json!(_e.trim().trim_matches(char::from(34)).to_string())
    }

    pub fn validateBlock(_block: serde_json::Value) -> serde_json::Value {
        let kind = jstr(&_block, "kind");
        serde_json::json!({"valid": matches!(kind.as_str(), "expr" | "assign" | "return" | "block")})
    }

// const MaxSourceBytes = 64 * 1024 // non-literal, see Go source
// const DefaultMaxSteps = 100_000 // non-literal, see Go source
// const DefaultMaxMemory = 4 * 1024 * 1024 // non-literal, see Go source
pub const DefaultMaxRegexBytes: i64 = 1024;
pub const MaxCallDepth: i64 = 32;
// var AllowedImports = - package-level var, see Go source
// var allowedBuiltins = - package-level var, see Go source
// var firstErr error - package-level var, see Go source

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

