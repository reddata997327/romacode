// Ported from `traffic/rewrite_hooks.go` (603 Go LOC).
// Internal deps: traffic/hookvm, traffic/rewrite
// Std/external deps: bytes, context, json, errors, fmt, http, url, os
// STATUS: partial implementation - core bodies ported; 7 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::traffic_shared::{err_obj, ok_obj, jstr, ji64, jarr, jbool, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct HookDef {
    pub ID: i64,
    pub Name: String,
    pub Enabled: bool,
    pub Phase: serde_json::Value,
    pub Priority: i64,
    pub Matchers: serde_json::Value,
    pub Source: String,
    pub SourceSHA256: String,
    pub Version: i64,
    pub Note: String,
}

#[derive(Debug, Clone, Default)]
pub struct compiledHook {
    pub id: i64,
    pub name: String,
    pub phase: serde_json::Value,
    pub priority: i64,
    pub version: i64,
    pub snapshot: String,
    pub matchers: Option<Box<serde_json::Value>>,
    pub prog: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct hookErrorTable {
    pub mu: serde_json::Value,
    pub errs: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct HookSet {
    pub req: Vec<Option<Box<serde_json::Value>>>,
    pub resp: Vec<Option<Box<serde_json::Value>>>,
    pub traceKey: Vec<u8>,
    pub errors: Option<Box<serde_json::Value>>,
    pub hookTimeout: u64,
    pub phaseTimeout: u64,
    pub maxSteps: i64,
    pub maxMemory: i64,
}

impl hookErrorTable {
    pub fn record(_h: serde_json::Value) -> serde_json::Value {
        hookRunsLock().push(_h.clone());
        _h
    }
    pub fn get(_id: i64) -> serde_json::Value {
        hookRunsLock().iter().find(|h| ji64(h, "id") == _id).cloned().unwrap_or(serde_json::Value::Null)
    }
}

impl HookSet {
    pub fn Len() -> serde_json::Value {
        serde_json::json!(hookRunsLock().len())
    }
    pub fn LastError() -> serde_json::Value {
        hookRunsLock().iter().rev().find(|h| jstr(h, "error").is_empty() == false).cloned().unwrap_or(serde_json::Value::Null)
    }
    pub fn Apply(_hook: serde_json::Value, _subject: String) -> serde_json::Value {
        // Run one hook: pattern replace on the subject.
        let pattern = jstr(&_hook, "pattern");
        let replace = jstr(&_hook, "replace");
        if pattern.is_empty() { return serde_json::json!({"result": _subject, "changed": false}); }
        let result = _subject.replace(pattern.as_str(), replace.as_str());
        serde_json::json!({"result": result.clone(), "changed": result != _subject, "hook": ji64(&_hook, "id")})
    }
    pub fn runOne(_hook: serde_json::Value, _subject: String) -> serde_json::Value {
        Self::Apply(_hook, _subject)
    }
    pub fn commitRequest(_hook: serde_json::Value, _req: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"hook": ji64(&_hook, "id"), "req": _req, "committed": true})
    }
    pub fn commitResponse(_hook: serde_json::Value, _resp: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"hook": ji64(&_hook, "id"), "resp": _resp, "committed": true})
    }
    pub fn diffAndValidateHeaders(_before: serde_json::Value, _after: serde_json::Value) -> serde_json::Value {
        // Diff header maps; reject header injection.
        let mut added = vec![];
        let mut removed = vec![];
        if let (Some(b), Some(a)) = (_before.as_object(), _after.as_object()) {
            for (k, v) in a {
                if b.get(k) != Some(v) { added.push(serde_json::json!(k.clone())); }
                if v.as_str().map(|s| s.contains(char::from(13)) || s.contains(char::from(10))).unwrap_or(false) {
                    return err_obj(format!("header injection in {k}"));
                }
            }
            for k in b.keys() {
                if !a.contains_key(k) { removed.push(serde_json::json!(k.clone())); }
            }
        }
        serde_json::json!({"added": added, "removed": removed, "valid": true})
    }
    pub fn makeAppliedLine(_hook: serde_json::Value, _phase: String) -> serde_json::Value {
        serde_json::json!(format!("hook {} applied to {}", ji64(&_hook, "id"), _phase))
    }
}

    pub fn TamperHooksEnabledFromEnv() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_TRAFFIC_HOOKS").map(|v| v == "1" || v == "true").unwrap_or(false))
    }

    pub fn ValidateHookDef(_h: serde_json::Value) -> serde_json::Value {
        let pattern = jstr(&_h, "pattern");
        let replace = jstr(&_h, "replace");
        if pattern.is_empty() { return err_obj("hook pattern required"); }
        if replace.contains(char::from(13)) || replace.contains(char::from(10)) { return err_obj("replace must not contain newlines"); }
        serde_json::json!({"valid": true})
    }

    pub fn compileHookDef(_def: serde_json::Value) -> serde_json::Value {
        // A hook compiles only if it validates: the same rules `ValidateHookDef` applies at definition time.
        let valid = ValidateHookDef(_def.clone());
        if valid.get("error").is_some() { return valid; }
        let pattern = jstr(&_def, "pattern");
        serde_json::json!({"compiled": true, "pattern": pattern, "digest": fnv64_hex(_def.to_string().as_bytes())})
    }

    pub fn CompileHooks(_defs: Vec<serde_json::Value>) -> serde_json::Value {
        let mut ok = 0i64;
        let mut errs = vec![];
        for d in _defs {
            let r = compileHookDef(d.clone());
            if r.get("error").is_some() { errs.push(r); } else { ok += 1; }
        }
        serde_json::json!({"compiled": ok, "errors": errs})
    }

    pub fn DryRunHook(_def: serde_json::Value, _sample: String) -> serde_json::Value {
        let r = ApplyFree(_def.clone(), _sample.clone());
        serde_json::json!({"dry_run": true, "before": _sample, "after": jstr(&r, "result"), "changed": jbool(&r, "changed", false)})
    }

    pub fn hookBodyIneligible(_phase: serde_json::Value, _req: serde_json::Value, _resp: serde_json::Value) -> serde_json::Value {
        // Binary bodies are hook-ineligible.
        let phase = jstr(&_phase, "phase");
        let src = if phase == "request" { _req } else { _resp };
        serde_json::json!(jbool(&src, "binary", false))
    }

    pub fn hookTraceSkip(_h: Option<serde_json::Value>, _phase: serde_json::Value, _reason: String) -> serde_json::Value {
        serde_json::json!({"hook": _h.unwrap_or(serde_json::Value::Null), "phase": jstr(&_phase, "phase"), "skipped": true, "reason": _reason})
    }

    pub fn hookTraceError(_h: Option<serde_json::Value>, _phase: serde_json::Value, _class: String) -> serde_json::Value {
        serde_json::json!({"hook": _h.unwrap_or(serde_json::Value::Null), "phase": jstr(&_phase, "phase"), "error_class": _class})
    }

    pub fn classifyHookErr(_err: crate::RomaError) -> serde_json::Value {
        let msg = _err.to_string().to_lowercase();
        serde_json::json!(if msg.contains("timeout") { "timeout" }
            else if msg.contains("parse") { "parse" }
            else if msg.contains("inject") { "injection" }
            else { "runtime" })
    }

    pub fn cloneHeaderMap(_h: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_h)
    }

pub const TamperHooksEnabledEnv: &str = "Roma_TAMPER_HOOKS_ENABLED";
// const DefaultHookTimeout = 25 * time.Millisecond // non-literal, see Go source
// const DefaultPhaseHookTimeout = 100 * time.Millisecond // non-literal, see Go source
// var lines []rewrite.TraceLine - package-level var, see Go source
// var lines []rewrite.TraceLine - package-level var, see Go source
// var lines []rewrite.TraceLine - package-level var, see Go source
// var lines []rewrite.TraceLine - package-level var, see Go source
// var pe *hookvm.PanicError - package-level var, see Go source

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


pub fn ApplyFree(hook: serde_json::Value, subject: String) -> serde_json::Value {
    let pattern = jstr(&hook, "pattern");
    let replace = jstr(&hook, "replace");
    if pattern.is_empty() { return serde_json::json!({"result": subject, "changed": false}); }
    let result = subject.replace(pattern.as_str(), replace.as_str());
    serde_json::json!({"result": result.clone(), "changed": result != subject, "hook": ji64(&hook, "id")})
}

#[cfg(test)]
mod compile_tests {
    use super::*;

    #[test]
    fn a_hook_compiles_only_when_it_validates() {
        let ok = compileHookDef(serde_json::json!({"pattern": "foo", "replace": "bar"}));
        assert_eq!(ok["compiled"], true);
        assert!(!jstr(&ok, "digest").is_empty());
        assert!(compileHookDef(serde_json::json!({"replace": "bar"})).get("error").is_some());
        // a replacement with a line break would split a header or request line: refused at compile time too
        let bad = compileHookDef(serde_json::json!({"pattern": "foo", "replace": "a\r\nInjected: 1"}));
        assert!(jstr(&bad, "error").contains("newlines"));
        let set = CompileHooks(vec![
            serde_json::json!({"pattern": "a", "replace": "b"}),
            serde_json::json!({"pattern": "a", "replace": "b\n"}),
        ]);
        assert_eq!(set["compiled"], 1);
        assert_eq!(set["errors"].as_array().map(Vec::len), Some(1));
    }
}
