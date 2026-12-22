// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Guard runtime state: gate config + audit event ring.
use std::sync::{Mutex, OnceLock};

static GATE: OnceLock<Mutex<serde_json::Value>> = OnceLock::new();
static EVENTS: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();

pub fn gate_lock() -> std::sync::MutexGuard<'static, serde_json::Value> {
    GATE.get_or_init(|| Mutex::new(serde_json::json!({"deny_tools": []})))
        .lock().unwrap_or_else(|p| p.into_inner())
}

pub fn events_lock() -> std::sync::MutexGuard<'static, Vec<serde_json::Value>> {
    EVENTS.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn record_event(kind: String, payload: serde_json::Value) {
    let mut e = events_lock();
    e.push(serde_json::json!({"kind": kind, "payload": payload,
        "at": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64}));
    if e.len() > 500 { let over = e.len() - 500; e.drain(0..over); }
}

pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value { serde_json::json!({"error": msg.to_string()}) }
pub fn ok_obj() -> serde_json::Value { serde_json::json!({"ok": true}) }
pub fn jstr(v: &serde_json::Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string() }
pub fn ji64(v: &serde_json::Value, k: &str) -> i64 { v.get(k).and_then(|x| x.as_i64()).unwrap_or(0) }
pub fn jarr(v: &serde_json::Value, k: &str) -> Vec<serde_json::Value> { v.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default() }
