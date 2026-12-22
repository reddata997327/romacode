// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Shared runtime state for the intercept engine: the rule registry, the
//! enabled-tools set, the judge config, the pending (ask) queue, the audit
//! trace ring and the stateful-guard lease table. Go used package-level
//! vars guarded by sync.Mutex; these are the same, ported to OnceLock<Mutex>.

use std::sync::{Mutex, OnceLock};

fn slot<T>(cell: &'static OnceLock<Mutex<T>>, init: fn() -> T) -> std::sync::MutexGuard<'static, T> {
    cell.get_or_init(|| Mutex::new(init())).lock().unwrap_or_else(|p| p.into_inner())
}

// ---- rule registry ---------------------------------------------------------
static RULES: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
static RULES_LOADED: OnceLock<Mutex<bool>> = OnceLock::new();
static ENABLED_TOOLS: OnceLock<Mutex<Option<Vec<String>>>> = OnceLock::new();
static JUDGE_CFG: OnceLock<Mutex<serde_json::Value>> = OnceLock::new();
static ENABLED_TOOLS_DIRTY: OnceLock<Mutex<bool>> = OnceLock::new();

pub fn rules_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    slot(&RULES, Vec::new)
}

pub fn rules_loaded() -> std::sync::MutexGuard<'static, bool> {
    slot(&RULES_LOADED, || false)
}

pub fn enabled_tools_lock() -> std::sync::MutexGuard<'static, Option<Vec<String>>> {
    slot(&ENABLED_TOOLS, || None)
}

pub fn enabled_tools_dirty() -> std::sync::MutexGuard<'static, bool> {
    slot(&ENABLED_TOOLS_DIRTY, || true)
}

pub fn judge_cfg_lock() -> std::sync::MutexGuard<'static, serde_json::Value> {
    slot(&JUDGE_CFG, || serde_json::json!({
        "upstreamProxyCheck": true,
        "toolProxyCheck": true,
        "reviewer": "",
        "completer": "",
        "mode": "auto",
        "askOnUndetermined": true,
        "maxRiskForAutoAllow": 30,
    }))
}

// ---- pending (ask) queue ---------------------------------------------------
static PENDING: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
static PENDING_SEQ: OnceLock<Mutex<i64>> = OnceLock::new();

pub fn pending_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    slot(&PENDING, Vec::new)
}

pub fn pending_next_id() -> i64 {
    let mut seq = slot(&PENDING_SEQ, || 0);
    *seq += 1;
    *seq
}

static PINS: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
static GRANTS: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
static EXEMPTIONS: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
static RESOLVE_CACHE: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();

pub fn pins_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    slot(&PINS, Vec::new)
}

pub fn grants_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    slot(&GRANTS, Vec::new)
}

pub fn exemptions_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    slot(&EXEMPTIONS, Vec::new)
}

pub fn resolve_cache_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&RESOLVE_CACHE, std::collections::BTreeMap::new)
}

// ---- audit trace ring ------------------------------------------------------
static TRACE: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
const TRACE_CAP: usize = 500;

pub fn trace_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    slot(&TRACE, Vec::new)
}

pub fn trace_push(e: serde_json::Value) {
    let mut t = trace_lock();
    t.push(e);
    if t.len() > TRACE_CAP {
        let over = t.len() - TRACE_CAP;
        t.drain(0..over);
    }
}

// ---- stateful guard lease table -------------------------------------------
static LEASES: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
static BASELINES: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
static CLOCK_OVERRIDE: OnceLock<Mutex<Option<String>>> = OnceLock::new();
static GUARD_ENABLED: OnceLock<Mutex<Option<bool>>> = OnceLock::new();
static GUARD_TTL: OnceLock<Mutex<Option<u64>>> = OnceLock::new();

pub fn leases_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&LEASES, std::collections::BTreeMap::new)
}

pub fn baselines_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&BASELINES, std::collections::BTreeMap::new)
}

pub fn clock_override() -> std::sync::MutexGuard<'static, Option<String>> {
    slot(&CLOCK_OVERRIDE, || None)
}

pub fn guard_enabled_lock() -> std::sync::MutexGuard<'static, Option<bool>> {
    slot(&GUARD_ENABLED, || None)
}

pub fn guard_ttl_lock() -> std::sync::MutexGuard<'static, Option<u64>> {
    slot(&GUARD_TTL, || None)
}

// ---- context bags (Go: context.WithValue) ---------------------------------
static CTX_CONV: OnceLock<Mutex<std::collections::BTreeMap<String, i64>>> = OnceLock::new();
static CTX_SCOPE: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
static CTX_ACTOR: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
static CTX_GUARD: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
static CTX_REVIEW: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
static CTX_TRACE: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();

pub fn ctx_conv_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, i64>> {
    slot(&CTX_CONV, std::collections::BTreeMap::new)
}

pub fn ctx_scope_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&CTX_SCOPE, std::collections::BTreeMap::new)
}

pub fn ctx_actor_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&CTX_ACTOR, std::collections::BTreeMap::new)
}

pub fn ctx_guard_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&CTX_GUARD, std::collections::BTreeMap::new)
}

pub fn ctx_review_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&CTX_REVIEW, std::collections::BTreeMap::new)
}

pub fn ctx_trace_lock() -> std::sync::MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    slot(&CTX_TRACE, std::collections::BTreeMap::new)
}

// ---- small shared helpers --------------------------------------------------
pub fn now_iso() -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    let secs = now.as_secs() as i64;
    let ms = now.subsec_millis();
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (h, mi, s) = ((rem / 3600) as u32, ((rem % 3600) / 60) as u32, (rem % 60) as u32);
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let yy = if m <= 2 { y + 1 } else { y };
    format!("{yy:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}.{ms:03}Z")
}

pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value {
    serde_json::json!({ "error": msg.to_string() })
}

pub fn ok_obj() -> serde_json::Value {
    serde_json::json!({ "ok": true })
}

pub fn jstr(v: &serde_json::Value, key: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or_default().to_string()
}

pub fn ji64(v: &serde_json::Value, key: &str) -> i64 {
    v.get(key).and_then(|x| x.as_i64()).unwrap_or(0)
}

pub fn jbool(v: &serde_json::Value, key: &str, def: bool) -> bool {
    v.get(key).and_then(|x| x.as_bool()).unwrap_or(def)
}

pub fn jarr(v: &serde_json::Value, key: &str) -> Vec<serde_json::Value> {
    v.get(key).and_then(|x| x.as_array()).cloned().unwrap_or_default()
}

/// fnv64 digest (hex) used for config digests / input digests.
pub fn fnv64_hex(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_ids_increase() {
        let a = pending_next_id();
        let b = pending_next_id();
        assert!(b > a);
    }

    #[test]
    fn trace_ring_caps() {
        for i in 0..600 {
            trace_push(serde_json::json!({"i": i}));
        }
        assert!(trace_lock().len() <= TRACE_CAP);
    }

    #[test]
    fn fnv_stable() {
        assert_eq!(fnv64_hex(b"abc"), fnv64_hex(b"abc"));
        assert_ne!(fnv64_hex(b"abc"), fnv64_hex(b"abd"));
    }
}
