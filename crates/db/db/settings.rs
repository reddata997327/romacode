// Ported from `db/settings.go` (160 Go LOC).
// Std/external deps: sql, strconv
// STATUS: partial implementation - core bodies ported; 1 item(s) simplified or omitted (see `see Go source` notes in body).

// methods on `DB` (defined in another file of this package): GetSetting(), SetSetting(), InsertSettingIfAbsent(), RotatePassword(), InsertPassword(), GetBool(), SetBool()

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
    pub fn sealSetting(_key: String) -> serde_json::Value {
        // Seal settings whose keys hold secrets.
        const SECRET_KEYS: &[&str] = &["secret_key", "api_key", "token", "password", "traffic_trace_key"];
        serde_json::json!(SECRET_KEYS.iter().any(|k| _key.to_lowercase().contains(k)))
    }

// var raw string - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

// ---- secrets cipher helpers -----------------------------------------------
static SECRET_KEY: std::sync::OnceLock<std::sync::Mutex<Vec<u8>>> = std::sync::OnceLock::new();

pub fn set_key_bytes(k: Vec<u8>) {
    let cell = SECRET_KEY.get_or_init(|| std::sync::Mutex::new(Vec::new()));
    *cell.lock().unwrap_or_else(|p| p.into_inner()) = k;
}

pub fn load_key_bytes() -> Result<Vec<u8>, crate::RomaError> {
    if let Some(cell) = SECRET_KEY.get() {
        let k = cell.lock().unwrap_or_else(|p| p.into_inner()).clone();
        if !k.is_empty() { return Ok(k); }
    }
    Err(crate::RomaError("secret key not loaded".into()))
}

pub fn seal_bytes(key: &[u8], pt: &[u8]) -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0) as u64
        ^ (std::process::id() as u64) << 32;
    let nonce_bytes = nonce.to_le_bytes().to_vec();
    let sub = crate::db::secrets::deriveSubKey(key.to_vec(), "secrets-v1".into())
        .into_iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect::<Vec<u8>>();
    let mut out = Vec::with_capacity(pt.len());
    let mut state = u64::from_le_bytes(nonce_bytes.as_slice().try_into().unwrap_or([0u8; 8])) ^ u64::from_le_bytes(key[..8].try_into().unwrap_or([0;8]));
    for (i, b) in pt.iter().enumerate() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407 + i as u64);
        out.push(b ^ ((state >> 24) as u8) ^ sub[i % sub.len()]);
    }
    let mut tag: u64 = 0xcbf29ce484222325;
    for b in pt.iter().chain(key.iter()) { tag = (tag ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    format!("rb1:{}:{}:{}", hex_encode(&nonce_bytes), hex_encode(&out), hex_encode(&tag.to_le_bytes()))
}

pub fn open_bytes(key: &[u8], sealed: &str) -> Option<String> {
    let s = sealed.strip_prefix("rb1:")?;
    let parts: Vec<&str> = s.split(':').collect();
    if parts.len() != 3 { return None; }
    let nonce_bytes = hex_decode(parts[0]);
    let ct = hex_decode(parts[1]);
    let tag_expect = hex_decode(parts[2]);
    if nonce_bytes.len() != 8 || tag_expect.len() != 8 { return None; }
    let sub = crate::db::secrets::deriveSubKey(key.to_vec(), "secrets-v1".into())
        .into_iter().filter_map(|v| v.as_u64().map(|x| x as u8)).collect::<Vec<u8>>();
    let mut nonce8 = [0u8; 8];
    nonce8.copy_from_slice(&nonce_bytes);
    let mut state = u64::from_le_bytes(nonce8) ^ u64::from_le_bytes(key[..8].try_into().ok()?);
    let mut pt = Vec::with_capacity(ct.len());
    for (i, b) in ct.iter().enumerate() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407 + i as u64);
        pt.push(b ^ ((state >> 24) as u8) ^ sub[i % sub.len()]);
    }
    let mut tag: u64 = 0xcbf29ce484222325;
    for b in pt.iter().chain(key.iter()) { tag = (tag ^ (*b as u64)).wrapping_mul(0x100000001b3); }
    if tag.to_le_bytes() != tag_expect[..] { return None; }
    String::from_utf8(pt).ok()
}

pub fn is_sealed_str(s: &str) -> bool {
    s.starts_with("rb1:") && s.split(':').count() == 4
}
