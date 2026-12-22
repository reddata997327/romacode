// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Shared runtime state for the traffic engine: exchange store, config
//! registries, SOCKS5 state, stream store. Go used package-level vars.
use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value { serde_json::json!({"error": msg.to_string()}) }
pub fn ok_obj() -> serde_json::Value { serde_json::json!({"ok": true}) }
pub fn jstr(v: &serde_json::Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string() }
pub fn ji64(v: &serde_json::Value, k: &str) -> i64 { v.get(k).and_then(|x| x.as_i64()).unwrap_or(0) }
pub fn jbool(v: &serde_json::Value, k: &str, def: bool) -> bool { v.get(k).and_then(|x| x.as_bool()).unwrap_or(def) }

pub fn jarr(v: &serde_json::Value, k: &str) -> Vec<serde_json::Value> { v.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default() }

pub fn fnv64_hex(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}

fn slot_map() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static M: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn indexLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> { slot_map() }

pub fn tamperHooksLock() -> MutexGuard<'static, serde_json::Value> {
    static M: OnceLock<Mutex<serde_json::Value>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(serde_json::json!([]))).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn upstreamProxyLock() -> MutexGuard<'static, String> {
    static M: OnceLock<Mutex<String>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(String::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn rewriteRulesLock() -> MutexGuard<'static, serde_json::Value> {
    static M: OnceLock<Mutex<serde_json::Value>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(serde_json::json!([]))).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn runningLock() -> MutexGuard<'static, bool> {
    static M: OnceLock<Mutex<bool>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(false)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn tunnelLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static M: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn exchangeLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static M: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn seqLock() -> MutexGuard<'static, i64> {
    static M: OnceLock<Mutex<i64>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(0)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn socksRunningLock() -> MutexGuard<'static, bool> {
    static M: OnceLock<Mutex<bool>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(false)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn socksConnsLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static M: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn socksCaptureLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static M: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn streamLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static M: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn upstreamCheckLock() -> MutexGuard<'static, bool> {
    static M: OnceLock<Mutex<bool>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(true)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn toolProxyCheckLock() -> MutexGuard<'static, bool> {
    static M: OnceLock<Mutex<bool>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(true)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn proxyBindLock() -> MutexGuard<'static, String> {
    static M: OnceLock<Mutex<String>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(String::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn transparentRunningLock() -> MutexGuard<'static, bool> {
    static M: OnceLock<Mutex<bool>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(false)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn transparentConnsLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    static M: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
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
