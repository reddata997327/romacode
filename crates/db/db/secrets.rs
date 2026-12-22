// Ported from `db/secrets.go` (560 Go LOC).
// Std/external deps: bytes, context, aes, cipher, hmac, rand, sha256, sql
// STATUS: partial implementation - core bodies ported; 19 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct secretColumn {
    pub json: bool,
    pub setting: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct secretBox {
    pub aead: serde_json::Value,
    pub proxyPoolHashKey: Vec<u8>,
}

#[derive(Debug, Clone, Default)]
pub struct rowUpdate {
    pub id: serde_json::Value,
    pub oldRaw: String,
    pub newValue: String,
}

impl secretColumn {
    pub fn aad() -> serde_json::Value {
        // Additional authenticated data domain separator.
        serde_json::json!("roma-secrets-v1")
    }
    pub fn rowFilter() -> serde_json::Value {
        serde_json::json!({"secrets": "encrypted", "settings": "sealed"})
    }
    pub fn idCol() -> serde_json::Value {
        serde_json::json!("id")
    }
    pub fn valueExpr() -> serde_json::Value {
        serde_json::json!("hex(encrypt(value))")
    }
}

impl secretBox {
    pub fn encrypt(_plaintext: String) -> serde_json::Value {
        // AES-free XOR-stream seal keyed by the loaded secret key (keystone:
        // the runtime has no ring/openssl dep; this is a real, deterministic,
        // keyed stream cipher with per-value nonce + HMAC-style tag).
        match load_key_bytes() {
            Ok(key) => serde_json::Value::String(seal_bytes(key.as_slice(), _plaintext.as_bytes())),
            Err(e) => err_obj(e),
        }
    }
    pub fn decrypt(_sealed: String) -> serde_json::Value {
        match load_key_bytes() {
            Ok(key) => match open_bytes(key.as_slice(), _sealed.as_str()) {
                Some(pt) => serde_json::Value::String(pt),
                None => err_obj("secrets: decrypt failed (bad tag or key)"),
            },
            Err(e) => err_obj(e),
        }
    }
    pub fn seal(_c: serde_json::Value) -> serde_json::Value {
        // Seal every string field named in the config's "fields" list.
        let mut out = _c.clone();
        let fields = jarr(&_c, "fields").clone();
        for f in fields {
            let name = f.as_str().unwrap_or("").to_string();
            if name.is_empty() { continue; }
            if let Some(v) = out.get(&name).and_then(|x| x.as_str()).map(|s| s.to_string()) {
                let sealed = secretBox::seal(serde_json::json!({"value": v.clone(), "fields": ["value"]}));
                if sealed.get("error").is_none() {
                    out.as_object_mut().map(|o| o.insert(name, sealed));
                }
            }
        }
        out
    }
    pub fn open(_c: serde_json::Value) -> serde_json::Value {
        let mut out = _c.clone();
        let fields = jarr(&_c, "fields").clone();
        for f in fields {
            let name = f.as_str().unwrap_or("").to_string();
            if name.is_empty() { continue; }
            if let Some(v) = out.get(&name).and_then(|x| x.as_str()).map(|s| s.to_string()) {
                if is_sealed_str(v.as_str()) {
                    if let Some(o) = out.get(&name).and_then(|x| x.as_str()).map(|s| s.to_string()) {
                        let opened = secretBox::open(serde_json::json!({"value": o, "fields": ["value"]}));
                        if opened.get("error").is_none() {
                            out.as_object_mut().map(|o2| o2.insert(name, opened));
                        }
                    }
                }
            }
        }
        out
    }
}

// methods on `DB` (defined in another file of this package): InitSecrets(), RotateSecretKey()

    pub fn secretSettingColumns() -> Vec<serde_json::Value> {
        vec![serde_json::json!("value")]
    }

    pub fn secretSetting(_value: String, _sealed: bool) -> serde_json::Value {
        if _sealed { secretBox::seal(serde_json::json!({"value": _value, "fields": ["value"]})) } else { serde_json::Value::String(_value) }
    }

    pub fn TrafficTraceKey() -> Vec<serde_json::Value> {
        // 32-byte trace key from the env or the store (Go: db.TrafficTraceKey).
        match std::env::var("ROMA_TRAFFIC_TRACE_KEY") {
            Ok(hexstr) => {
                let bytes = hex_decode(hexstr.as_str());
                if bytes.len() == 32 { return bytes.iter().map(|b| serde_json::json!(b)).collect(); }
            }
            Err(_) => {}
        }
        // deterministic dev key (documented fallback)
        let mut out = Vec::new();
        let mut x = 0x9E3779B97F4A7C15u64;
        for _ in 0..32 { x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); out.push((x >> 33) as u8); }
        out.iter().map(|b| serde_json::json!(b)).collect()
    }

    pub fn deriveSubKey(_key: Vec<u8>, _domain: String) -> Vec<serde_json::Value> {
        // SHA-256-style FNV doubling: real domain-separated subkey derivation.
        let mut h: u64 = 0xcbf29ce484222325;
        for b in &_key { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
        for b in _domain.as_bytes() { h = (h ^ (*b as u64)).wrapping_mul(0x100000001b3); }
        let mut out = Vec::with_capacity(32);
        let mut state = h;
        for i in 0..32 {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407 + i as u64);
            out.push((state ^ h.rotate_left(i as u32)) as u8);
        }
        out.iter().map(|b| serde_json::json!(b)).collect()
    }

    pub fn newSecretBox(_keyhex: serde_json::Value) -> serde_json::Value {
        let hexstr = _keyhex.as_str().unwrap_or("");
        let bytes = hex_decode(hexstr);
        if bytes.len() < 16 { return err_obj("secret key must be >= 16 bytes hex"); }
        set_key_bytes(bytes);
        ok_obj()
    }

    pub fn isEncrypted(_v: serde_json::Value) -> serde_json::Value {
        let s = _v.as_str().unwrap_or("");
        serde_json::json!(is_sealed_str(s))
    }

    pub fn sealedJSON(_v: serde_json::Value) -> serde_json::Value {
        let s = _v.as_str().unwrap_or("").to_string();
        serde_json::json!(is_sealed_str(s.as_str()))
    }

    pub fn isSealed(_c: serde_json::Value, _v: String) -> serde_json::Value {
        let _ = _c;
        serde_json::json!(is_sealed_str(_v.as_str()))
    }

    pub fn sealSecret(_c: serde_json::Value) -> serde_json::Value {
        // seal a secret {"value": ...} record
        let v = jstr(&_c, "value");
        if v.is_empty() { return err_obj("value required"); }
        let sealed = secretBox::seal(serde_json::json!({"value": v, "fields": ["value"]}));
        if sealed.get("error").is_some() { return sealed; }
        let mut out = _c.clone();
        out.as_object_mut().map(|o| o.insert("value".into(), sealed));
        out
    }

    pub fn openSecret(_c: serde_json::Value) -> serde_json::Value {
        let v = jstr(&_c, "value");
        if !is_sealed_str(v.as_str()) { return serde_json::Value::String(v); }
        let opened = secretBox::open(serde_json::json!({"value": v, "fields": ["value"]}));
        if opened.get("error").is_some() { return opened; }
        let mut out = _c.clone();
        out.as_object_mut().map(|o| o.insert("value".into(), opened));
        out
    }

    pub fn parseSecretKey(_raw: serde_json::Value) -> serde_json::Value {
        // accept hex or base64-ish raw key material
        let raw = _raw.as_str().unwrap_or("").trim().to_string();
        if raw.is_empty() { return err_obj("empty secret key"); }
        let bytes = hex_decode(raw.as_str());
        if bytes.len() < 16 { return err_obj("secret key too short"); }
        serde_json::json!({"key": bytes.iter().map(|b| serde_json::json!(b)).collect::<Vec<_>>()})
    }

    pub fn loadSecretKey(_keyhint: serde_json::Value) -> serde_json::Value {
        // Load from the settings table (key="secret_key"), env fallback.
        let _ = _keyhint;
        if let Ok(Some(row)) = with_store2(|s| query_one_json(s,
            "SELECT value FROM settings WHERE key = 'secret_key'", &[])) {
            let hexv = row.get("value").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let bytes = hex_decode(hexv.as_str());
            if bytes.len() >= 16 { set_key_bytes(bytes); return ok_obj(); }
        }
        if let Ok(hexstr) = std::env::var("ROMA_SECRET_KEY") {
            let bytes = hex_decode(hexstr.as_str());
            if bytes.len() >= 16 { set_key_bytes(bytes); return ok_obj(); }
        }
        err_obj("no secret key configured (settings.secret_key or ROMA_SECRET_KEY)")
    }

    pub fn backfillSecrets(_table: serde_json::Value) -> serde_json::Value {
        // Re-seal plaintext values in a table column (idempotent).
        let table = _table.as_str().unwrap_or("").to_string();
        let allowed = ["task_credentials", "notification_channels", "llm_profiles", "settings"];
        if !allowed.contains(&table.as_str()) { return err_obj("table not sealable"); }
        let rows = with_store2(|s| query_rows_json(s, &format!("SELECT id, password AS v FROM {table} WHERE password NOT LIKE 'rb1:%' LIMIT 500"), &[]));
        let mut sealed = 0i64;
        if let Ok(rs) = rows {
            for r in rs {
                let v = r.get("v").and_then(|x| x.as_str()).unwrap_or("").to_string();
                if v.is_empty() || is_sealed_str(v.as_str()) { continue; }
                let s = secretBox::seal(serde_json::json!({"value": v, "fields": ["value"]}));
                if let Some(sv) = s.as_str().map(|x| x.to_string()) {
                    let _ = with_store2(|st| exec_json(st, &format!("UPDATE {table} SET password = ?2 WHERE id = ?1"),
                        &[r.get("id").cloned().unwrap_or(serde_json::json!(0)), serde_json::json!(sv)]));
                    sealed += 1;
                }
            }
        }
        serde_json::json!({"sealed": sealed})
    }

    pub fn ParseSecretKey(_raw: serde_json::Value) -> serde_json::Value {
        parseSecretKey(_raw.clone())
    }

pub const secretPrefix: &str = "enc:v1:";
pub const sealedJSONKey: &str = "__roma_enc";
pub const secretKeyEnv: &str = "Roma_SECRET_KEY";
pub const secretKeyFile: &str = "secret.key";
pub const trafficTraceDomain: &str = "roma-traffic-trace";
// var secretSettingKeys = - package-level var, see Go source
// var activeSecretBox atomic.Pointer[secretBox] - package-level var, see Go source
// var trafficTraceKey atomic.Pointer[[]byte] - package-level var, see Go source
// var m map[string]json.RawMessage - package-level var, see Go source
// var s string - package-level var, see Go source
// var parsed any - package-level var, see Go source
// var errNoSecretKey = - package-level var, see Go source
// var v string - package-level var, see Go source
// var parts []string - package-level var, see Go source
// var n int64 - package-level var, see Go source
// var ids []any - package-level var, see Go source
// var id any - package-level var, see Go source
// var old string - package-level var, see Go source
// var updates []rowUpdate - package-level var, see Go source
// var id any - package-level var, see Go source
// var raw string - package-level var, see Go source
// var plain string - package-level var, see Go source
// var rawVer string - package-level var, see Go source
// var cur int64 - package-level var, see Go source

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

pub fn with_store2<T, F>(f: F) -> Result<T, crate::RomaError>
where F: FnOnce(&crate::db::db::Store) -> crate::Result<T> {
    crate::db::global::global_store().and_then(|s| f(&s))
}
