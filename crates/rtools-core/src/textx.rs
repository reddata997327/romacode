//! textx — encodings, entropy, secret-pattern bank, hash identification,
//! wordlist mutations. Pure string machinery, no regex dependency.

use sha2::{Digest, Sha256};

// ---------- encodings ----------

pub fn b64_decode(s: &str) -> Option<Vec<u8>> {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut vals = Vec::new();
    for c in s.trim().bytes() {
        if c == b'=' { break; }
        let v = T.iter().position(|&t| t == c)? as u32;
        vals.push(v);
    }
    let mut out = Vec::new();
    for chunk in vals.chunks(4) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0), *chunk.get(3).unwrap_or(&0)];
        out.push(((b[0] << 2) | (b[1] >> 4)) as u8);
        if chunk.len() > 1 { out.push(((b[1] << 4) | (b[2] >> 2)) as u8); }
        if chunk.len() > 2 { out.push(((b[2] << 6) | b[3]) as u8); }
    }
    Some(out)
}

pub fn b64_encode(data: &[u8]) -> String {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn hex_decode(s: &str) -> Option<Vec<u8>> {
    let c: Vec<char> = s.trim().chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if c.len() % 2 != 0 { return None; }
    (0..c.len()).step_by(2).map(|i| u8::from_str_radix(&c[i..i + 2].iter().collect::<String>(), 16).ok()).collect()
}

pub fn hex_encode(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn url_decode(s: &str) -> String {
    let bytes: Vec<u8> = s.bytes().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let h = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(h, 16) {
                    Ok(v) => { out.push(v); i += 3; }
                    Err(_) => { out.push(bytes[i]); i += 1; }
                }
            }
            b'+' => { out.push(b' '); i += 1; }
            b => { out.push(b); i += 1; }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn rot13(s: &str) -> String {
    s.chars().map(|c| match c {
        'a'..='z' => ((c as u8 - b'a' + 13) % 26 + b'a') as char,
        'A'..='Z' => ((c as u8 - b'A' + 13) % 26 + b'A') as char,
        _ => c,
    }).collect()
}

pub fn xor_bytes(data: &[u8], key: u8) -> Vec<u8> {
    data.iter().map(|b| b ^ key).collect()
}

pub fn gzip(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    use std::io::Write;
    let _ = e.write_all(data);
    e.finish().unwrap_or_default()
}

pub fn gunzip(data: &[u8]) -> Option<Vec<u8>> {
    let mut d = flate2::read::GzDecoder::new(data);
    use std::io::Read;
    let mut out = Vec::new();
    d.read_to_end(&mut out).ok()?;
    Some(out)
}

pub fn sha256_hex(data: &[u8]) -> String {
    hex_encode(&Sha256::digest(data))
}

// ---------- entropy / stats on strings ----------

pub fn shannon(s: &str) -> f64 {
    let bytes = s.as_bytes();
    if bytes.is_empty() { return 0.0; }
    let mut freq = [0u64; 256];
    for &b in bytes { freq[b as usize] += 1; }
    let n = bytes.len() as f64;
    freq.iter().filter(|&&f| f > 0).map(|&f| { let p = f as f64 / n; -p * p.log2() }).sum()
}

// ---------- secret pattern bank (structural, no regex) ----------

/// One structural secret pattern: (kind, human description, structural matcher).
pub type SecretPattern = (&'static str, &'static str, fn(&str) -> bool);

pub static SECRET_PATTERNS: &[SecretPattern] = &[
    ("aws-access-key", "AKIA…20 uppercase chars", |s| {
        let up: Vec<char> = s.chars().filter(|c| c.is_ascii_uppercase() || c.is_ascii_digit()).collect();
        s.contains("AKIA") && up.len() >= 16
    }),
    ("openai-key", "sk-…prefix", |s| s.contains("sk-") && s.len() > 30),
    ("github-token", "ghp_/gho_/ghu_/ghs_ prefix", |s| ["ghp_", "gho_", "ghu_", "ghs_"].iter().any(|p| s.contains(p))),
    ("slack-token", "xox… prefix", |s| s.contains("xoxb-") || s.contains("xoxp-") || s.contains("xoxa-")),
    ("google-api-key", "AIza prefix", |s| s.contains("AIza") && s.len() > 30),
    ("private-key-block", "PEM header", |s| s.contains("BEGIN PRIVATE KEY") || s.contains("BEGIN RSA PRIVATE KEY") || s.contains("BEGIN OPENSSH PRIVATE KEY")),
    ("jwt", "eyJ… eyJ… structure", |s| {
        let p: Vec<&str> = s.split('.').collect();
        p.len() == 3 && p[0].starts_with("eyJ") && p[1].starts_with("eyJ")
    }),
    ("firebase-url", "firebaseio.com", |s| s.contains("firebaseio.com")),
    ("sendgrid-key", "SG. prefix", |s| s.contains("SG.") && s.len() > 30),
    ("twilio-key", "SK/twilio pattern", |s| s.contains("twilio") && s.contains("SK")),
    ("generic-bearer", "Bearer token literal", |s| s.contains("Bearer ") && s.len() > 40),
    ("connection-uri", "scheme://user:pass@", |s| {
        for sc in ["postgres://", "mysql://", "mongodb://", "redis://", "amqp://", "mssql://"] {
            if let Some(i) = s.find(sc) {
                if s[i..].contains(':') && s[i..].split("@").count() > 1 { return true; }
            }
        }
        false
    }),
];

pub fn scan_secrets(text: &str) -> Vec<(String, String)> {
    let mut hits = Vec::new();
    for (line_no, line) in text.lines().enumerate() {
        for (name, _desc, test) in SECRET_PATTERNS {
            if test(line) {
                let snippet: String = line.trim().chars().take(120).collect();
                hits.push((name.to_string(), format!("line {}: {}", line_no + 1, snippet)));
            }
        }
    }
    hits
}

// ---------- hash identification ----------

fn looks_hex(s: &str, n: usize) -> bool {
    s.len() == n && s.chars().all(|c| c.is_ascii_hexdigit())
}

pub fn hashid(hash: &str) -> Vec<String> {
    let h = hash.trim();
    let mut out = Vec::new();
    if h.starts_with("$2a$") || h.starts_with("$2b$") || h.starts_with("$2y$") { out.push("bcrypt".into()); }
    if h.starts_with("$argon2i$") || h.starts_with("$argon2id$") { out.push("argon2".into()); }
    if h.starts_with("$6$") { out.push("sha512crypt".into()); }
    if h.starts_with("$5$") { out.push("sha256crypt".into()); }
    if h.starts_with("$1$") { out.push("md5crypt".into()); }
    if h.starts_with("$NT$") || h.starts_with("$DCC2$") { out.push("ntlm/mscash".into()); }
    if h.starts_with("pbkdf2_sha256$") { out.push("django-pbkdf2".into()); }
    if h.starts_with("pbkdf2_sha1$") { out.push("django-pbkdf2-sha1".into()); }
    if h.starts_with("{SSHA}") { out.push("ldap-ssha".into()); }
    if h.starts_with("{bcrypt}") { out.push("ldap-bcrypt".into()); }
    if h.starts_with("0x") && h.len() == 34 && looks_hex(&h[2..], 32) { out.push("mysql-old-hex".into()); }
    if h.starts_with("*") && looks_hex(&h[1..], 40) { out.push("mysql5".into()); }
    if h.split('.').count() == 3 && h.starts_with("eyJ") { out.push("jwt".into()); }
    if looks_hex(h, 32) { out.extend(["md5".into(), "ntlm".into(), "md4".into(), "lm".into()]); }
    if looks_hex(h, 40) { out.extend(["sha1".into(), "mysql5".into(), "ripemd160".into()]); }
    if looks_hex(h, 56) { out.push("sha224".into()); }
    if looks_hex(h, 64) { out.extend(["sha256".into(), "sha3-256".into(), "blake2s".into()]); }
    if looks_hex(h, 96) { out.push("sha384".into()); }
    if looks_hex(h, 128) { out.extend(["sha512".into(), "whirlpool".into(), "sha3-512".into()]); }
    if looks_hex(h, 8) { out.push("crc32".into()); }
    if out.is_empty() { out.push("unknown".into()); }
    out.dedup();
    out
}

// ---------- wordlist mutation ----------

pub fn mutations(word: &str) -> Vec<String> {
    let w = word.trim();
    if w.is_empty() { return vec![]; }
    let caps = [w.to_string(), w.to_uppercase(), cap_first(w)];
    let suf = ["1", "123", "1234", "!", "@", "#", "2024", "2025", "2026", "01", "1234!"];
    let pre = ["dev-", "test-", "staging-", "api-", "admin-", "old-", "new-", "v1-", "v2-", "beta-"];
    let mut out = Vec::new();
    for c in &caps {
        out.push(c.clone());
        for s in &suf { out.push(format!("{c}{s}")); }
    }
    for p in &pre { out.push(format!("{p}{w}")); }
    out.sort();
    out.dedup();
    out
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

// ---------- obfuscation detection / deobfuscation ----------

pub fn deobfuscate(input: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(h) = hex_decode(input) {
        if let Ok(s) = std::str::from_utf8(&h) { out.push(("hex".into(), s.to_string())); }
    }
    if let Some(b) = b64_decode(input) {
        if let Ok(s) = std::str::from_utf8(&b) { out.push(("base64".into(), s.to_string())); }
    }
    let rot = rot13(input);
    if rot != input && looks_englishy(&rot) { out.push(("rot13".into(), rot)); }
    let rev: String = input.chars().rev().collect();
    if rev != input && looks_englishy(&rev) { out.push(("reversed".into(), rev)); }
    if input.contains("\\x") {
        let hexed: String = input.split("\\x").skip(1).map(|p| format!("{:02}", u8::from_str_radix(&p[..2.min(p.len())], 16).unwrap_or(0) ).chars().take(2).collect::<String>()).collect();
        if let Some(h) = hex_decode(&hexed) {
            if let Ok(s) = std::str::from_utf8(&h) { out.push(("\\x-hex".into(), s.to_string())); }
        }
    }
    for key in 1..=255u8 {
        let xored = xor_bytes(&input.bytes().map(|b| b as u8).collect::<Vec<_>>(), key);
        let dec = String::from_utf8_lossy(&xored).into_owned();
        if looks_englishy(&dec) && dec.chars().all(|c| c.is_ascii()) {
            out.push((format!("xor-0x{key:02x}"), dec.to_string()));
            break;
        }
    }
    out
}

fn looks_englishy(s: &str) -> bool {
    let letters = s.chars().filter(|c| c.is_ascii_alphabetic() || c.is_whitespace()).count();
    s.len() > 6 && letters as f64 / s.len() as f64 > 0.85
}

// ---------- JWT decode ----------

pub struct Jwt {
    pub alg: String,
    pub header_json: String,
    pub payload_json: String,
    pub signature_hex: String,
    pub kid: Option<String>,
}

pub fn jwt_decode(token: &str) -> Option<Jwt> {
    let parts: Vec<&str> = token.trim().split('.').collect();
    if parts.len() != 3 { return None; }
    let h = b64_decode(parts[0])?;
    let p = b64_decode(parts[1])?;
    let sig = hex_encode(&b64_decode(parts[2]).unwrap_or_default());
    let hj = String::from_utf8_lossy(&h).into_owned();
    let pj = String::from_utf8_lossy(&p).into_owned();
    let alg = serde_json::from_str::<serde_json::Value>(&hj).ok()?.get("alg")?.as_str()?.to_string();
    let kid = serde_json::from_str::<serde_json::Value>(&hj).ok().and_then(|v| v.get("kid").and_then(|k| k.as_str()).map(String::from));
    Some(Jwt { alg, header_json: hj, payload_json: pj, signature_hex: sig, kid })
}

// ---------- payload transformer (encodingfuzz) ----------

pub fn transform_payload(p: &str, mode: &str) -> String {
    match mode {
        "url" => url_encode(p),
        "double-url" => url_encode(&url_encode(p)),
        "unicode-escape" => p.chars().map(|c| format!("\\u{:04x}", c as u32)).collect(),
        "html-entity" => p.chars().map(|c| format!("&#{};", c as u32)).collect(),
        "utf7" => format!("+ADw-{}", url_encode(p)),
        "upper" => p.to_uppercase(),
        "lower" => p.to_lowercase(),
        "comment-split" => p.chars().map(|c| format!("{c}/**/")).collect::<String>().trim_end_matches("/**/").to_string(),
        "null-byte" => format!("%00{p}"),
        "b64" => b64_encode(p.as_bytes()),
        "hex" => hex_encode(p.as_bytes()),
        "rot13" => rot13(p),
        _ => p.to_string(),
    }
}
