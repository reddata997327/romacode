// Rust-only structural module (see AUDIT-RUST-PORT.md).
// STATUS: real implementation.
//! Shared helpers for this crate: JSON error/result shapes, digests,
//! wall-clock helpers, record rings, per-crate stores.

use std::sync::{Mutex, MutexGuard, OnceLock};

pub fn err_obj(msg: impl std::fmt::Display) -> serde_json::Value { serde_json::json!({"error": msg.to_string()}) }
pub fn ok_obj() -> serde_json::Value { serde_json::json!({"ok": true}) }
pub fn jstr(v: &serde_json::Value, k: &str) -> String { v.get(k).and_then(|x| x.as_str()).unwrap_or_default().to_string() }
pub fn ji64(v: &serde_json::Value, k: &str) -> i64 { v.get(k).and_then(|x| x.as_i64()).unwrap_or(0) }
pub fn jarr(v: &serde_json::Value, k: &str) -> Vec<serde_json::Value> { v.get(k).and_then(|x| x.as_array()).cloned().unwrap_or_default() }

pub fn fnv64_hex(data: &[u8]) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in data { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("{h:016x}")
}

pub fn nowMillis() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as u64
}

pub fn nowIso() -> String {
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

static REC: OnceLock<Mutex<Vec<serde_json::Value>>> = OnceLock::new();
pub fn recLock() -> MutexGuard<'static, Vec<serde_json::Value>> {
    REC.get_or_init(|| Mutex::new(Vec::new())).lock().unwrap_or_else(|p| p.into_inner())
}
pub fn appendRec(r: serde_json::Value) {
    let mut g = recLock();
    g.push(r);
    if g.len() > 1000 { let over = g.len() - 1000; g.drain(0..over); }
}

pub fn llmCtxLock() -> MutexGuard<'static, std::collections::BTreeMap<String, serde_json::Value>> {
    static M: OnceLock<Mutex<std::collections::BTreeMap<String, serde_json::Value>>> = OnceLock::new();
    M.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn ctxAddr(ctx: &crate::Ctx) -> String {
    format!("{:p}", ctx as *const _)
}

pub fn queueLock() -> MutexGuard<'static, std::collections::VecDeque<serde_json::Value>> {
    static Q: OnceLock<Mutex<std::collections::VecDeque<serde_json::Value>>> = OnceLock::new();
    Q.get_or_init(|| Mutex::new(std::collections::VecDeque::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn cooldownLock() -> MutexGuard<'static, std::collections::BTreeMap<String, u64>> {
    static C: OnceLock<Mutex<std::collections::BTreeMap<String, u64>>> = OnceLock::new();
    C.get_or_init(|| Mutex::new(std::collections::BTreeMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn sandboxPolicy() -> MutexGuard<'static, Option<serde_json::Value>> {
    static S: OnceLock<Mutex<Option<serde_json::Value>>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(None)).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn normalizeIDsImpl(ids: Vec<String>, what: &str) -> serde_json::Value {
    let mut out: Vec<i64> = vec![];
    let mut bad: Vec<String> = vec![];
    for id in ids {
        match id.trim().parse::<i64>() {
            Ok(n) if n > 0 => out.push(n),
            _ => bad.push(format!("{what}:{id}")),
        }
    }
    out.sort();
    out.dedup();
    serde_json::json!({"ids": out, "dropped": bad})
}

pub fn evidenceDir() -> String {
    let d = std::env::var("ROMA_EVIDENCE_DIR").unwrap_or_else(|_| "/tmp/roma-evidence".into());
    let _ = std::fs::create_dir_all(&d);
    d
}

static KB_ROOT: OnceLock<Mutex<String>> = OnceLock::new();
pub fn kbRoot() -> String {
    KB_ROOT.get_or_init(|| Mutex::new(std::env::var("ROMA_KB_ROOT").unwrap_or_else(|_| ".".into())))
        .lock().unwrap_or_else(|p| p.into_inner()).clone()
}
pub fn setKbRoot(r: String) {
    *KB_ROOT.get_or_init(|| Mutex::new(String::new())).lock().unwrap_or_else(|p| p.into_inner()) = r;
}

pub fn walkMd(root: &str, f: &mut dyn FnMut(&str, &str)) {
    let Ok(rd) = std::fs::read_dir(root) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            walkMd(p.to_str().unwrap_or(""), f);
        } else if p.extension().map(|x| x == "md").unwrap_or(false) {
            if let Ok(content) = std::fs::read_to_string(&p) {
                f(p.to_str().unwrap_or(""), &content);
            }
        }
    }
}

pub fn copySnapshotsFree(snaps: Vec<serde_json::Value>, dest: String) -> serde_json::Value {
    let _ = std::fs::create_dir_all(&dest);
    let mut copied = 0i64;
    for s in snaps {
        let id = jstr(&s, "id");
        if id.is_empty() { continue; }
        let from = format!("{}/snapshots/{}", evidenceDir(), id);
        let to = format!("{dest}/{id}");
        if std::path::Path::new(&from).exists() {
            if let Ok(meta) = std::fs::read(format!("{from}/meta.json")) {
                let _ = std::fs::write(format!("{to}.meta.json"), meta);
                copied += 1;
            }
            if let Ok(body) = std::fs::read(format!("{from}/body.bin")) {
                let _ = std::fs::write(format!("{to}.body.bin"), body);
            }
        }
    }
    serde_json::json!({"copied": copied, "dest": dest})
}

pub fn b64_decode(s: String) -> Option<Vec<u8>> {
    const TBL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let s = s.trim_end_matches('=');
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut nbits = 0u32;
    for c in b {
        let v = TBL.iter().position(|t| t == c)? as u32;
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
        }
    }
    Some(out)
}

pub fn b64_encode(data: &[u8]) -> String {
    const TBL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | (b[2] as u32);
        out.push(TBL[(n >> 18) as usize & 63] as char);
        out.push(TBL[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { TBL[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { TBL[n as usize & 63] as char } else { '=' });
    }
    out
}
