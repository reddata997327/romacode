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

// ---- S3 signed request helpers (archivestore only) --------------------------
pub fn s3Bucket() -> String {
    std::env::var("ROMA_S3_BUCKET").unwrap_or_default()
}

/// Lowercase hex SHA-256, the SigV4 payload-hash shape.
pub fn sha256_hex(data: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect()
}

fn hmac_sha256(key: &[u8], msg: &[u8]) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let mut k = key.to_vec();
    if k.len() > 64 { k = Sha256::digest(&k).to_vec(); }
    while k.len() < 64 { k.push(0); }
    let ipad: Vec<u8> = k.iter().map(|b| b ^ 0x36).collect();
    let opad: Vec<u8> = k.iter().map(|b| b ^ 0x5c).collect();
    let inner = Sha256::digest([&ipad[..], msg].concat()).to_vec();
    Sha256::digest([&opad[..], &inner[..]].concat()).to_vec()
}

/// URI-encode one path segment, AWS style: unreserved bytes stay literal,
/// everything else becomes `%XX` with uppercase hex. Call per segment; the
/// canonical URI joins the encoded segments with literal `/`.
pub fn s3UriEncode(segment: &str) -> String {
    let mut out = String::new();
    for b in segment.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// UTC wall clock in SigV4 shapes: (`20260101`, `20260101T093015Z`).
pub fn amzDate() -> (String, String) {
    let secs = (nowMillis() / 1000) as i64;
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
    let day = format!("{yy:04}{m:02}{d:02}");
    (day.clone(), format!("{day}T{h:02}{mi:02}{s:02}Z"))
}

/// Per-segment URI encoding of an S3 object key, joined with literal `/`
/// (AWS path-style: encode each segment, never the separators).
pub fn s3KeyPath(key: &str) -> String {
    key.split('/').map(s3UriEncode).collect::<Vec<_>>().join("/")
}

/// Pure SigV4 core: signs a path-style S3 request. Returns the
/// `Authorization` header value (the `x-amz-date` is `amz.1`).
/// Kept pure of env/IO so the vectors are testable as-is.
fn sigv4_auth(method: &str, host: &str, bucket: &str, key: &str, payload_hash: &str, amz: &(String, String), access: &str, secret: &str, region: &str) -> String {
    let mut uri = String::from("/");
    uri.push_str(&s3UriEncode(bucket));
    for seg in key.split('/') { uri.push('/'); uri.push_str(&s3UriEncode(seg)); }
    let signed_headers = "host;x-amz-content-sha256;x-amz-date";
    let canonical_headers = format!("host:{host}\nx-amz-content-sha256:{payload_hash}\nx-amz-date:{}\n", amz.1);
    let canonical_request = format!("{method}\n{uri}\n\n{canonical_headers}\n{signed_headers}\n{payload_hash}");
    let scope = format!("{}/{}/s3/aws4_request", amz.0, region);
    let string_to_sign = format!("AWS4-HMAC-SHA256\n{}\n{scope}\n{}", amz.1, sha256_hex(canonical_request.as_bytes()));
    let k = hmac_sha256(format!("AWS4{secret}").as_bytes(), amz.0.as_bytes());
    let k = hmac_sha256(&k, region.as_bytes());
    let k = hmac_sha256(&k, b"s3");
    let k = hmac_sha256(&k, b"aws4_request");
    let signature: String = hmac_sha256(&k, string_to_sign.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    format!("AWS4-HMAC-SHA256 Credential={access}/{scope}, SignedHeaders={signed_headers}, Signature={signature}")
}

/// Host of the configured endpoint (scheme stripped), for signing and for
/// reqwest, which derives its Host header from the same URL.
fn s3Host(endpoint: &str) -> String {
    let rest = endpoint.strip_prefix("https://").or_else(|| endpoint.strip_prefix("http://")).unwrap_or(endpoint);
    rest.split('/').next().unwrap_or("").to_string()
}

/// One signed S3 request: SigV4 headers on every call (GET/PUT/DELETE/range).
fn s3Send(method: &str, endpoint: &str, key: &str, payload_hash: &str, extra: Option<(String, String)>, body: Option<Vec<u8>>, timeout: u64) -> serde_json::Value {
    let access = std::env::var("ROMA_S3_ACCESS_KEY").unwrap_or_default();
    let secret = std::env::var("ROMA_S3_SECRET_KEY").unwrap_or_default();
    let region = std::env::var("ROMA_S3_REGION").unwrap_or_else(|_| "us-east-1".to_string());
    let amz = amzDate();
    let auth = sigv4_auth(method, &s3Host(endpoint), &s3Bucket(), key, payload_hash, &amz, &access, &secret, &region);
    let url = format!("{}/{}/{}", endpoint.trim_end_matches('/'), s3Bucket(), s3KeyPath(key));
    let client = match reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(timeout)).build() {
        Ok(c) => c, Err(e) => return err_obj(e),
    };
    let mut req = match method {
        "PUT" => client.put(&url),
        "DELETE" => client.delete(&url),
        _ => client.get(&url),
    };
    req = req.header("x-amz-content-sha256", payload_hash)
        .header("x-amz-date", amz.1)
        .header("Authorization", auth);
    if let Some((h, v)) = extra { req = req.header(h, v); }
    if let Some(b) = body { req = req.body(b); }
    match req.send() {
        Ok(r) => {
            let status = r.status().as_u16() as i64;
            let bytes = r.bytes().unwrap_or_default();
            if method == "GET" {
                serde_json::json!({"status": status, "body_b64": b64_encode(bytes.as_ref()), "len": bytes.len()})
            } else {
                serde_json::json!({"status": status})
            }
        }
        Err(e) => err_obj(format!("s3 {method}: {e}")),
    }
}

pub fn s3Request(method: String, key: String, body: Option<Vec<u8>>) -> serde_json::Value {
    let endpoint = std::env::var("ROMA_S3_ENDPOINT").unwrap_or_default();
    if endpoint.is_empty() || std::env::var("ROMA_S3_ACCESS_KEY").unwrap_or_default().is_empty()
        || std::env::var("ROMA_S3_SECRET_KEY").unwrap_or_default().is_empty() {
        return err_obj("s3 not configured (ROMA_S3_ENDPOINT/ACCESS_KEY/SECRET_KEY)");
    }
    if s3Bucket().is_empty() { return err_obj("s3 bucket not configured (ROMA_S3_BUCKET)"); }
    let payload_hash = sha256_hex(body.as_deref().unwrap_or(b""));
    s3Send(&method, &endpoint, &key, &payload_hash, None, body, 120)
}

pub fn s3RequestRange(method: String, key: String, start: i64, end: i64) -> serde_json::Value {
    let endpoint = std::env::var("ROMA_S3_ENDPOINT").unwrap_or_default();
    if endpoint.is_empty() || std::env::var("ROMA_S3_ACCESS_KEY").unwrap_or_default().is_empty()
        || std::env::var("ROMA_S3_SECRET_KEY").unwrap_or_default().is_empty() {
        return err_obj("s3 not configured (ROMA_S3_ENDPOINT/ACCESS_KEY/SECRET_KEY)");
    }
    if s3Bucket().is_empty() { return err_obj("s3 bucket not configured (ROMA_S3_BUCKET)"); }
    let m = if method.is_empty() { "GET".to_string() } else { method };
    let payload_hash = sha256_hex(b"");
    s3Send(&m, &endpoint, &key, &payload_hash, Some(("Range".to_string(), format!("bytes={start}-{end}"))), None, 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_payload_hash_is_the_known_sha256() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"hello"), "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824");
    }

    #[test]
    fn signing_key_chain_matches_the_independent_reference() {
        // Expected hex computed with Python's hmac/hashlib for the same inputs.
        let k = hmac_sha256(b"AWS4roma-test-secret", b"20260101");
        let k = hmac_sha256(&k, b"us-east-1");
        let k = hmac_sha256(&k, b"s3");
        let k = hmac_sha256(&k, b"aws4_request");
        let hex: String = k.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(hex, "b1ef826dc70552b27654f34dd98dae06644d182b3cc31fce7c177f50e9317566");
    }

    #[test]
    fn sigv4_matches_the_independent_reference_vector() {
        // Full canonical-request vector computed with Python's hmac/hashlib.
        let amz = ("20260101".to_string(), "20260101T093015Z".to_string());
        let auth = sigv4_auth("PUT", "s3.example.test", "roma-bucket", "roma/tasks/x.bin",
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824", &amz,
            "AKIDEXAMPLE", "roma-test-secret", "us-east-1");
        assert_eq!(auth, "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20260101/us-east-1/s3/aws4_request, SignedHeaders=host;x-amz-content-sha256;x-amz-date, Signature=0e9692c1580dbf06eeac3e1787172208a064d8fcd16d9801efaa33c103441fac");
    }

    #[test]
    fn uri_and_key_encoding_aws_style() {
        assert_eq!(s3UriEncode("a b&c~d"), "a%20b%26c~d");
        assert_eq!(s3KeyPath("roma/tasks/a b.bin"), "roma/tasks/a%20b.bin");
    }
}
