// Ported from `traffic/ca.go` (210 Go LOC).
// Std/external deps: rand, rsa, tls, x509, pkix, pem, errors, fmt
// STATUS: real implementation - a live X.509 CA on ECDSA P-256 (ring):
// self-signed root generated on first use, per-host leaf certificates
// signed by it (SAN DNS/IP), PEM on disk under caDir(), capped cache.
// The hand-rolled DER encoder below covers exactly the certificate
// profile this CA issues (no generic ASN.1 parser by design).

use crate::traffic_shared::{err_obj, jstr};

use ring::rand::{SecureRandom, SystemRandom};
use ring::signature::{EcdsaKeyPair, KeyPair, ECDSA_P256_SHA256_FIXED_SIGNING};

#[derive(Debug, Clone, Default)]
pub struct mitmCA {
    pub ca: Option<Box<serde_json::Value>>,
    pub mu: serde_json::Value,
    pub certs: serde_json::Value,
}

// ---- base64 (PEM transport; std-only, same shape as the other crates) --------

const B64TBL: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

pub fn b64_encode(data: &[u8]) -> String {
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | (b[2] as u32);
        out.push(B64TBL[(n >> 18) as usize & 63] as char);
        out.push(B64TBL[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 { B64TBL[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if chunk.len() > 2 { B64TBL[n as usize & 63] as char } else { '=' });
    }
    out
}

pub fn b64_decode(s: &str) -> Option<Vec<u8>> {
    let s: String = s.chars().filter(|c| !c.is_whitespace()).collect();
    let s = s.trim_end_matches('=');
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc: u32 = 0;
    let mut nbits = 0u32;
    for c in s.bytes() {
        let v = B64TBL.iter().position(|t| *t == c)? as u32;
        acc = (acc << 6) | v;
        nbits += 6;
        if nbits >= 8 {
            nbits -= 8;
            out.push((acc >> nbits) as u8);
        }
    }
    Some(out)
}

// ---- DER primitives ----------------------------------------------------------

fn der_len(n: usize) -> Vec<u8> {
    if n < 0x80 { vec![n as u8] } else {
        let bytes = n.to_be_bytes();
        let start = bytes.iter().position(|b| *b != 0).unwrap_or(bytes.len() - 1);
        let mut out = vec![0x80 | (bytes.len() - start) as u8];
        out.extend_from_slice(&bytes[start..]);
        out
    }
}

fn der_tlv(tag: u8, content: &[u8]) -> Vec<u8> {
    let mut out = vec![tag];
    out.extend_from_slice(&der_len(content.len()));
    out.extend_from_slice(content);
    out
}

fn der_int(bytes: &[u8]) -> Vec<u8> {
    // Positive INTEGER: a leading 0x00 when the first byte has its high bit set.
    let mut v: Vec<u8> = bytes.iter().copied().skip_while(|b| *b == 0).collect();
    if v.is_empty() { v = vec![0]; }
    if v[0] & 0x80 != 0 { v.insert(0, 0x00); }
    der_tlv(0x02, &v)
}

fn der_oid(dotted: &str) -> Vec<u8> {
    let parts: Vec<u32> = dotted.split('.').filter_map(|p| p.parse().ok()).collect();
    let mut body = vec![(parts[0] * 40 + parts[1]) as u8];
    for p in &parts[2..] {
        let mut enc = vec![(*p & 0x7f) as u8];
        let mut v = *p >> 7;
        while v > 0 { enc.insert(0, ((v & 0x7f) as u8) | 0x80); v >>= 7; }
        body.extend_from_slice(&enc);
    }
    der_tlv(0x06, &body)
}

fn der_utf8(s: &str) -> Vec<u8> { der_tlv(0x0c, s.as_bytes()) }

fn der_utctime(s: &str) -> Vec<u8> { der_tlv(0x17, s.as_bytes()) }

fn der_bitstring(data: &[u8]) -> Vec<u8> {
    let mut content = vec![0u8]; // zero unused bits
    content.extend_from_slice(data);
    der_tlv(0x03, &content)
}

/// Named-bit BIT STRING with the strict-DER unused-bit count: drop trailing
/// zero bits from the last octet (X.509 named bitlists must minimize them).
fn der_named_bitstring(bits: &[u8]) -> Vec<u8> {
    let last = match bits.last() { Some(b) => *b, None => return der_bitstring(bits) };
    let mut unused = 0u8;
    let mut b = last;
    while b & 1 == 0 && unused < 8 { b >>= 1; unused += 1; }
    if unused == 8 { unused = 0; } // empty bit string edge
    let mut content = vec![unused];
    content.extend_from_slice(bits);
    der_tlv(0x03, &content)
}

fn der_octetstring(data: &[u8]) -> Vec<u8> { der_tlv(0x04, data) }

fn der_boolean_true() -> Vec<u8> { der_tlv(0x01, &[0xff]) }

fn der_explicit(tag: u8, inner: &[u8]) -> Vec<u8> { der_tlv(0xa0 | tag, inner) }

fn concat(parts: &[&[u8]]) -> Vec<u8> {
    let mut out = Vec::new();
    for p in parts { out.extend_from_slice(p); }
    out
}

fn der_seq(parts: &[&[u8]]) -> Vec<u8> { der_tlv(0x30, &concat(parts)) }

/// One RDN: SET OF SEQUENCE { type OID, value }.
fn der_rdn(oid: &[u8], value: &[u8]) -> Vec<u8> {
    der_tlv(0x31, &der_seq(&[oid, value]))
}

/// Name = SEQUENCE OF RDN, here a single CN (the only name this CA issues).
fn der_name(cn: &str) -> Vec<u8> {
    let cn_oid = der_oid("2.5.4.3");
    der_seq(&[&der_rdn(&cn_oid, &der_utf8(cn))])
}

const OID_ECDSA_WITH_SHA256: &str = "1.2.840.10045.4.3.2";
const OID_EC_PUBLIC_KEY: &str = "1.2.840.10045.2.1";
const OID_PRIME256V1: &str = "1.2.840.10045.3.1.7";
const OID_BASIC_CONSTRAINTS: &str = "2.5.29.19";
const OID_SUBJECT_ALT_NAME: &str = "2.5.29.17";
const OID_KEY_USAGE: &str = "2.5.29.15";
const OID_EXT_KEY_USAGE: &str = "2.5.29.37";
const OID_SERVER_AUTH: &str = "1.3.6.1.5.5.7.3.1";
const OID_SUBJECT_KEY_ID: &str = "2.5.29.14";
const OID_AUTHORITY_KEY_ID: &str = "2.5.29.35";

fn sig_alg() -> Vec<u8> { der_seq(&[&der_oid(OID_ECDSA_WITH_SHA256)]) }

fn spki(public_key: &[u8]) -> Vec<u8> {
    let alg = der_seq(&[&der_oid(OID_EC_PUBLIC_KEY), &der_oid(OID_PRIME256V1)]);
    der_seq(&[&alg, &der_bitstring(public_key)])
}

/// ECDSA-Sig-Val: DER SEQUENCE { INTEGER r, INTEGER s } from ring's raw r||s.
fn ecdsa_sig_der(raw: &[u8]) -> Vec<u8> {
    let (r, s) = raw.split_at(raw.len() / 2);
    der_seq(&[&der_int(r), &der_int(s)])
}

// ---- validity helpers ---------------------------------------------------------

/// Civil UTC breakdown from unix seconds: (year, month, day, hour, minute, second).
fn civil(unix: i64) -> (i64, u32, u32, u32, u32, u32) {
    let days = unix.div_euclid(86400);
    let rem = unix.rem_euclid(86400);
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
    (yy, m, d, h, mi, s)
}

/// UTCTime "YYMMDDHHMMSSZ" (valid through 2049, which this CA's 10-year
/// notAfter always is).
fn utctime(unix: i64) -> String {
    let (y, m, d, h, mi, s) = civil(unix);
    format!("{:02}{:02}{:02}{:02}{:02}{:02}Z", y % 100, m, d, h, mi, s)
}

fn validity() -> Vec<u8> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let not_after = now + 10 * 365 * 86400; // ten years
    der_seq(&[&der_utctime(&utctime(now)), &der_utctime(&utctime(not_after))])
}

// ---- certificate profile -------------------------------------------------------

/// RFC 5280 Subject Key Identifier: the extnValue OCTET STRING carries a
/// second (primitive) OCTET STRING of the SHA-1 hash of the subject public
/// key bit string (20 bytes). No SEQUENCE — the syntax is `SKI ::= KeyIdentifier`.
fn ski(public_key: &[u8]) -> Vec<u8> {
    let digest = sha1_bytes(public_key);
    der_seq(&[&der_oid(OID_SUBJECT_KEY_ID), &der_octetstring(&der_octetstring(&digest))])
}

/// RFC 5280 Authority Key Identifier: SEQ{ [0] keyIdentifier }.
fn aki(ski_bytes: &[u8]) -> Vec<u8> {
    let inner = der_tlv(0x80, ski_bytes);
    der_seq(&[&der_oid(OID_AUTHORITY_KEY_ID), &der_octetstring(&der_seq(&[&inner]))])
}

fn sha1_bytes(data: &[u8]) -> Vec<u8> {
    // SHA-1 (ring::digest::SHA1_FOR_LEGACY_USE_ONLY - the RFC 5280 key-id hash).
    ring::digest::digest(&ring::digest::SHA1_FOR_LEGACY_USE_ONLY, data).as_ref().to_vec()
}

/// Extensions for the CA cert: BasicConstraints critical CA:TRUE, KeyUsage
/// keyCertSign + cRLSign (bits 5 and 6, MSB-first: 0x04 | 0x02), SKI.
fn ca_extensions(public_key: &[u8]) -> Vec<u8> {
    let basic = der_seq(&[&der_oid(OID_BASIC_CONSTRAINTS), &der_boolean_true(), &der_octetstring(&der_seq(&[&der_boolean_true()]))]);
    let usage = der_seq(&[&der_oid(OID_KEY_USAGE), &der_boolean_true(), &der_octetstring(&der_named_bitstring(&[0x06u8]))]);
    let subject_id = ski(public_key);
    der_explicit(3, &der_seq(&[&basic, &usage, &subject_id]))
}

/// Extensions for a leaf: SAN (dNSName [2] or iPAddress [7]), EKU serverAuth,
/// BasicConstraints CA:FALSE (empty SEQUENCE, non-critical), SKI + AKI.
fn leaf_extensions(host: &str, leaf_public_key: &[u8], ca_public_key: &[u8]) -> Vec<u8> {
    let san_entry = match host.parse::<std::net::IpAddr>() {
        Ok(ip) => {
            let bytes = match ip {
                std::net::IpAddr::V4(v4) => v4.octets().to_vec(),
                std::net::IpAddr::V6(v6) => v6.octets().to_vec(),
            };
            der_tlv(0x87, &bytes) // [7] iPAddress, primitive
        }
        Err(_) => der_tlv(0x82, host.as_bytes()), // [2] dNSName, primitive
    };
    let san = der_seq(&[&der_oid(OID_SUBJECT_ALT_NAME), &der_boolean_true(), &der_octetstring(&der_seq(&[&san_entry]))]);
    let eku = der_seq(&[&der_oid(OID_EXT_KEY_USAGE), &der_octetstring(&der_seq(&[&der_oid(OID_SERVER_AUTH)]))]);
    let basic = der_seq(&[&der_oid(OID_BASIC_CONSTRAINTS), &der_octetstring(&der_seq(&[]))]);
    let subject_id = ski(leaf_public_key);
    let authority_id = aki(&sha1_bytes(ca_public_key));
    der_explicit(3, &der_seq(&[&san, &eku, &basic, &subject_id, &authority_id]))
}

/// Random positive serial (16 bytes, high bit cleared).
fn serial(rng: &SystemRandom) -> Vec<u8> {
    let mut buf = [0u8; 16];
    let _ = SystemRandom::fill(rng, &mut buf);
    buf[0] &= 0x7f;
    if buf[0] == 0 { buf[0] = 0x01; }
    buf.to_vec()
}

/// Build and sign one certificate with the given CA key.
/// `subject` is the cert's CN, `issuer` the signing cert's CN,
/// `public_key` the subject's SPKI key bytes, `extensions` the DER extension block.
fn build_certificate(rng: &SystemRandom, ca_pair: &EcdsaKeyPair, subject: &str, issuer: &str, public_key: &[u8], extensions: &[u8]) -> Result<Vec<u8>, String> {
    let tbs = der_seq(&[
        &der_explicit(0, &der_int(&[2])), // version v3
        &der_int(&serial(rng)),
        &sig_alg(),
        &der_name(issuer),
        &validity(),
        &der_name(subject),
        &spki(public_key),
        extensions,
    ]);
    let sig = EcdsaKeyPair::sign(ca_pair, rng, &tbs).map_err(|e| format!("x509: signing failed: {e}"))?;
    Ok(der_seq(&[&tbs, &sig_alg(), &der_bitstring(&ecdsa_sig_der(sig.as_ref()))]))
}

// ---- PEM -----------------------------------------------------------------------

pub fn pem_wrap(label: &str, der: &[u8]) -> String {
    let b64 = b64_encode(der);
    let mut out = format!("-----BEGIN {label}-----\n");
    for chunk in b64.as_bytes().chunks(64) {
        out.push_str(std::str::from_utf8(chunk).unwrap_or(""));
        out.push('\n');
    }
    out.push_str(&format!("-----END {label}-----\n"));
    out
}

/// Extract and base64-decode the body between the PEM markers; None when the
/// block is missing or the body does not decode.
pub fn pem_unwrap(pem: &str, label: &str) -> Option<Vec<u8>> {
    let begin = format!("-----BEGIN {label}-----");
    let end = format!("-----END {label}-----");
    let start = pem.find(&begin)? + begin.len();
    let stop = pem[start..].find(&end)? + start;
    let body: String = pem[start..stop].chars().filter(|c| !c.is_whitespace()).collect();
    b64_decode(&body)
}

// ---- CA state ------------------------------------------------------------------

#[derive(Clone)]
struct LoadedCA {
    pkcs8: Vec<u8>,
    pub_key: Vec<u8>,
    cert_der: Vec<u8>,
    subject: String,
}

static CA_LOCK: std::sync::OnceLock<std::sync::Mutex<Option<LoadedCA>>> = std::sync::OnceLock::new();
fn caLock() -> std::sync::MutexGuard<'static, Option<LoadedCA>> {
    CA_LOCK.get_or_init(|| std::sync::Mutex::new(None)).lock().unwrap_or_else(|p| p.into_inner())
}

/// Read the in-memory CA without holding the lock across work.
fn loadGlobalCA() -> Option<LoadedCA> {
    caLock().as_ref().map(|c| c.clone())
}

fn storeGlobalCA(ca: LoadedCA) {
    *caLock() = Some(ca);
}

static HOST_CERTS_LOCK: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, (String, String)>>> = std::sync::OnceLock::new();
fn hostLock() -> std::sync::MutexGuard<'static, std::collections::HashMap<String, (String, String)>> {
    HOST_CERTS_LOCK.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

const CA_SUBJECT_CN: &str = "Roma Traffic CA";

fn generate_key(rng: &SystemRandom) -> Result<Vec<u8>, String> {
    let doc = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, rng).map_err(|e| format!("x509: keygen failed: {e}"))?;
    Ok(doc.as_ref().to_vec())
}

fn pair_from_pkcs8(pkcs8: &[u8], rng: &SystemRandom) -> Result<EcdsaKeyPair, String> {
    EcdsaKeyPair::from_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, pkcs8, rng).map_err(|e| format!("x509: bad pkcs8: {e}"))
}

/// Generate a fresh self-signed CA (key pair + certificate), purely in memory.
fn generateCA() -> Result<LoadedCA, String> {
    let rng = SystemRandom::new();
    let pkcs8 = generate_key(&rng)?;
    let pair = pair_from_pkcs8(&pkcs8, &rng)?;
    let pub_key = pair.public_key().as_ref().to_vec();
    let cert = build_certificate(&rng, &pair, CA_SUBJECT_CN, CA_SUBJECT_CN, &pub_key, &ca_extensions(&pub_key))?;
    Ok(LoadedCA { pkcs8, pub_key, cert_der: cert, subject: CA_SUBJECT_CN.to_string() })
}

/// Write the CA material to disk (restricted perms on the keys).
fn writeCA(ca: &LoadedCA) -> Result<(), String> {
    let dir = caDir();
    std::fs::create_dir_all(&dir).map_err(|e| format!("x509: mkdir {dir}: {e}"))?;
    let key_pem = pem_wrap("PRIVATE KEY", &ca.pkcs8);
    let cert_pem = pem_wrap("CERTIFICATE", &ca.cert_der);
    for (name, data, mode) in [
        (caKeyName, key_pem.as_bytes(), 0o600),
        (caCertName, cert_pem.as_bytes(), 0o644),
        (caCerName, cert_pem.as_bytes(), 0o644),
        ("ca.key", key_pem.as_bytes(), 0o600),
        ("ca.crt", cert_pem.as_bytes(), 0o644),
    ] {
        let path = format!("{dir}/{name}");
        std::fs::write(&path, data).map_err(|e| format!("x509: write {path}: {e}"))?;
        let _ = std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(mode));
    }
    Ok(())
}

/// Ensure a CA exists: memory cache, then the files under caDir(), then a
/// fresh generated-and-persisted one. Each state source is handled without
/// holding the global lock across IO or signing.
fn ensureDiskCA() -> Result<LoadedCA, String> {
    if let Some(ca) = loadGlobalCA() { return Ok(ca); }
    let dir = caDir();
    let on_disk = (|| -> Option<LoadedCA> {
        let cert = pem_unwrap(&std::fs::read_to_string(format!("{dir}/{caCertName}")).ok()?, "CERTIFICATE")?;
        let key = pem_unwrap(&std::fs::read_to_string(format!("{dir}/{caKeyName}")).ok()?, "PRIVATE KEY")?;
        let pair = pair_from_pkcs8(&key, &SystemRandom::new()).ok()?;
        Some(LoadedCA { pkcs8: key, pub_key: pair.public_key().as_ref().to_vec(), cert_der: cert, subject: CA_SUBJECT_CN.to_string() })
    })();
    let ca = match on_disk {
        Some(ca) => ca,
        None => {
            let ca = generateCA()?;
            writeCA(&ca)?;
            ca
        }
    };
    storeGlobalCA(ca.clone());
    Ok(ca)
}

/// Sign a leaf for `host` with the loaded CA; returns (cert_pem, key_pem).
fn signLeaf(ca: &LoadedCA, host: &str) -> Result<(String, String), String> {
    let rng = SystemRandom::new();
    let leaf_pkcs8 = generate_key(&rng)?;
    let leaf = pair_from_pkcs8(&leaf_pkcs8, &rng)?;
    let signer = pair_from_pkcs8(&ca.pkcs8, &rng)?;
    let cert = build_certificate(&rng, &signer, host, &ca.subject, leaf.public_key().as_ref(), &leaf_extensions(host, leaf.public_key().as_ref(), &ca.pub_key))?;
    Ok((pem_wrap("CERTIFICATE", &cert), pem_wrap("PRIVATE KEY", &leaf_pkcs8)))
}

impl mitmCA {
    pub fn GetRootCA() -> serde_json::Value {
        match ensureDiskCA() {
            Ok(ca) => {
                let dir = caDir();
                let cert = format!("{dir}/{caCertName}");
                serde_json::json!({
                    "cert_path": cert, "exists": true, "generated": true,
                    "subject": format!("CN={}", ca.subject),
                })
            }
            Err(e) => {
                let dir = caDir();
                let cert = format!("{dir}/ca.crt");
                serde_json::json!({"cert_path": cert, "exists": std::path::Path::new(&cert).exists(), "error": e})
            }
        }
    }

    pub fn GetCert(_host: serde_json::Value) -> serde_json::Value {
        let host = jstr(&_host, "host");
        if host.is_empty() { return err_obj("x509: host required"); }
        let dir = caDir();
        let cert = format!("{dir}/certs/{host}.crt");
        let key = format!("{dir}/certs/{host}.key");
        let cached = hostLock().get(&host).cloned();
        let (cert_pem, key_pem) = match cached {
            Some(pair) => pair,
            None => {
                let ca = match ensureDiskCA() {
                    Ok(ca) => ca,
                    Err(e) => return err_obj(e),
                };
                match signLeaf(&ca, &host) {
                    Ok(pair) => pair,
                    Err(e) => return err_obj(e),
                }
            }
        };
        // Persist under certs/ and cache up to maxHostCerts entries.
        {
            let _ = std::fs::create_dir_all(format!("{dir}/certs"));
            let _ = std::fs::write(&cert, &cert_pem);
            let _ = std::fs::write(&key, &key_pem);
            let _ = std::fs::set_permissions(&key, std::os::unix::fs::PermissionsExt::from_mode(0o600));
            let mut g = hostLock();
            if !g.contains_key(&host) {
                if g.len() >= maxHostCerts as usize { g.clear(); }
                g.insert(host.clone(), (cert_pem, key_pem));
            }
        }
        serde_json::json!({"host": host, "cert": cert, "key": key, "issuer": format!("CN={CA_SUBJECT_CN}")})
    }
}

    pub fn loadCA(_dir: serde_json::Value) -> serde_json::Value {
        let d = _dir.as_str().unwrap_or("").to_string();
        let dir = if d.is_empty() { caDir() } else { d };
        let cert_path = format!("{dir}/{caCertName}");
        let key_path = format!("{dir}/{caKeyName}");
        let parsed = (|| -> Result<(), String> {
            let cert = pem_unwrap(&std::fs::read_to_string(&cert_path).map_err(|e| format!("{cert_path}: {e}"))?, "CERTIFICATE")
                .ok_or_else(|| format!("{cert_path}: PEM CERTIFICATE body does not decode"))?;
            let key = pem_unwrap(&std::fs::read_to_string(&key_path).map_err(|e| format!("{key_path}: {e}"))?, "PRIVATE KEY")
                .ok_or_else(|| format!("{key_path}: PEM PRIVATE KEY body does not decode"))?;
            let pair = pair_from_pkcs8(&key, &SystemRandom::new())?;
            storeGlobalCA(LoadedCA { pkcs8: key, pub_key: pair.public_key().as_ref().to_vec(), cert_der: cert, subject: CA_SUBJECT_CN.to_string() });
            Ok(())
        })();
        match parsed {
            Ok(_) => serde_json::json!({"loaded": true, "cert": cert_path, "key": key_path}),
            Err(e) => serde_json::json!({"loaded": false, "cert": cert_path, "key": key_path, "reason": e}),
        }
    }

    pub fn createFile(_name: String, _data: Vec<u8>, _perm: serde_json::Value) -> serde_json::Value {
        // Write a CA file with restricted perms.
        let dir = caDir();
        let _ = std::fs::create_dir_all(&dir);
        let path = format!("{dir}/{_name}");
        if let Err(e) = std::fs::write(&path, &_data) {
            return err_obj(e);
        }
        if let Some(mode) = _perm.as_u64() {
            let _ = std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(mode as u32));
        }
        serde_json::json!({"path": path, "len": _data.len()})
    }

    pub fn newCAFile(_err: serde_json::Value) -> serde_json::Value {
        let dir = caDir();
        let created = std::fs::create_dir_all(&dir).is_ok();
        let mut out = serde_json::json!({"dir": dir, "created": created});
        match ensureDiskCA() {
            Ok(_) => {
                out["cert"] = serde_json::json!(format!("{dir}/{caCertName}"));
                out["key"] = serde_json::json!(format!("{dir}/{caKeyName}"));
                out["subject"] = serde_json::json!(format!("CN={CA_SUBJECT_CN}"));
            }
            Err(e) => { out["error"] = serde_json::json!(e); }
        }
        out
    }

    pub fn parseCA(_data: serde_json::Value) -> serde_json::Value {
        // Parse PEM data (start/end markers) and require the body to decode.
        let text = _data.as_str().unwrap_or("").to_string();
        let is_cert = text.contains("BEGIN CERTIFICATE") && pem_unwrap(&text, "CERTIFICATE").is_some();
        let is_key = text.contains("BEGIN") && text.contains("PRIVATE KEY")
            && (pem_unwrap(&text, "PRIVATE KEY").is_some()
                || pem_unwrap(&text, "EC PRIVATE KEY").is_some()
                || pem_unwrap(&text, "RSA PRIVATE KEY").is_some());
        serde_json::json!({"is_cert": is_cert, "is_key": is_key, "valid": is_cert || is_key})
    }

pub const caKeyName: &str = "mitmproxy-ca.pem";
pub const caCertName: &str = "mitmproxy-ca-cert.pem";
pub const caCerName: &str = "mitmproxy-ca-cert.cer";
pub const maxHostCerts: i64 = 100;

// ---- local helpers (traffic part5) -----------------------------------------
pub fn nowIso() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let (yy, m, d, h, mi, s) = civil(secs);
    format!("{yy:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

pub fn caDir() -> String {
    std::env::var("ROMA_CA_DIR").unwrap_or_else(|_| "/tmp/roma-ca".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn der_shapes_round_trip() {
        // Length forms: short, one-byte long, two-byte long.
        assert_eq!(der_len(10), vec![10]);
        assert_eq!(der_len(200), vec![0x81, 200]);
        assert_eq!(der_len(300), vec![0x82, 1, 44]);
        // INTEGER keeps positives positive and strips padding.
        assert_eq!(der_int(&[0x80]), vec![0x02, 0x02, 0x00, 0x80]);
        assert_eq!(der_int(&[0x00, 0x00, 0x7f]), vec![0x02, 0x01, 0x7f]);
        // SEQUENCE nesting.
        let inner = der_int(&[5]);
        assert_eq!(der_seq(&[&inner]), vec![0x30, 0x03, 0x02, 0x01, 0x05]);
        // OID: 1.2.840.10045.4.3.2 (ecdsa-with-SHA256) has a known encoding.
        assert_eq!(der_oid(OID_ECDSA_WITH_SHA256), vec![0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02]);
    }

    #[test]
    fn pem_round_trip() {
        let der = vec![1u8, 2, 3, 4, 5];
        let pem = pem_wrap("CERTIFICATE", &der);
        assert!(pem.starts_with("-----BEGIN CERTIFICATE-----"));
        assert_eq!(pem_unwrap(&pem, "CERTIFICATE"), Some(der));
        assert_eq!(pem_unwrap(&pem, "PRIVATE KEY"), None);
    }

    #[test]
    fn utctime_shape() {
        // 2026-01-01T00:00:00Z = 1767225600; 2036-05-06T07:08:09Z = 2093670489.
        assert_eq!(utctime(1767225600), "260101000000Z");
        assert_eq!(utctime(2093670489), "360506070809Z");
    }

    #[test]
    fn ca_generates_and_signs_leaves() {
        // Redirect disk output so the test never touches /tmp/roma-ca.
        let tmp = std::env::temp_dir().join(format!("roma-ca-test-{}", std::process::id()));
        std::env::set_var("ROMA_CA_DIR", &tmp);
        let ca = ensureDiskCA().expect("generate CA");
        // The CA cert parses as PEM.
        let cert_pem = pem_wrap("CERTIFICATE", &ca.cert_der);
        assert!(pem_unwrap(&cert_pem, "CERTIFICATE").is_some());
        // Disk now holds the PEM pair, and a reload parses it.
        assert!(std::path::Path::new(&format!("{}/{caCertName}", tmp.display())).exists());
        assert!(std::path::Path::new(&format!("{}/{caKeyName}", tmp.display())).exists());
        let loaded = loadCA(serde_json::json!(tmp.to_string_lossy().to_string()));
        assert_eq!(loaded["loaded"], serde_json::json!(true));
        // A leaf signs and its PEM parses.
        let (leaf_cert, leaf_key) = signLeaf(&ca, "example.test").expect("sign leaf");
        assert!(pem_unwrap(&leaf_cert, "CERTIFICATE").is_some());
        assert!(pem_unwrap(&leaf_key, "PRIVATE KEY").is_some());
        // IP hosts take the iPAddress SAN path without panicking.
        let (ip_cert, _) = signLeaf(&ca, "127.0.0.1").expect("sign ip leaf");
        assert!(pem_unwrap(&ip_cert, "CERTIFICATE").is_some());
        // GetCert hands back the documented file paths.
        let leaf = mitmCA::GetCert(serde_json::json!({"host": "example.test"}));
        assert_eq!(leaf["host"], serde_json::json!("example.test"));
        assert!(leaf["cert"].as_str().unwrap_or("").ends_with("/certs/example.test.crt"));
        let _ = std::fs::remove_dir_all(&tmp);
        std::env::remove_var("ROMA_CA_DIR");
    }

    #[test]
    fn parse_ca_validates_decodable_bodies() {
        assert_eq!(parseCA(serde_json::json!(pem_wrap("CERTIFICATE", &vec![1u8, 2, 3]))), serde_json::json!({"is_cert": true, "is_key": false, "valid": true}));
        assert_eq!(parseCA(serde_json::json!("-----BEGIN CERTIFICATE-----\n!!!not-base64!!!\n-----END CERTIFICATE-----")), serde_json::json!({"is_cert": false, "is_key": false, "valid": false}));
    }

    #[test]
    fn root_profile_variants_parse_with_openssl() {
        // Isolate which root extension openssl's loader objects to: sign the
        // same TBS shape with each extension subset and parse each with the CLI.
        let rng = SystemRandom::new();
        let pkcs8 = generate_key(&rng).expect("keygen");
        let pair = pair_from_pkcs8(&pkcs8, &rng).expect("pkcs8");
        let pub_key = pair.public_key().as_ref().to_vec();
        let ext_basic = der_seq(&[&der_oid(OID_BASIC_CONSTRAINTS), &der_boolean_true(), &der_octetstring(&der_seq(&[&der_boolean_true()]))]);
        let ext_usage = der_seq(&[&der_oid(OID_KEY_USAGE), &der_boolean_true(), &der_octetstring(&der_named_bitstring(&[0x06u8]))]);
        let variants: Vec<(&str, Vec<u8>)> = vec![
            ("basic-only", ext_basic.clone()),
            ("usage-only", ext_usage.clone()),
            ("basic+usage", concat(&[&ext_basic, &ext_usage])),
        ];
        for (name, exts) in variants {
            let ext_block = der_explicit(3, &der_seq(&[&exts]));
            let cert = build_certificate(&rng, &pair, CA_SUBJECT_CN, CA_SUBJECT_CN, &pub_key, &ext_block).expect("build");
            let pem = pem_wrap("CERTIFICATE", &cert);
            let path = std::env::temp_dir().join(format!("roma-root-variant-{name}-{}.pem", std::process::id()));
            std::fs::write(&path, &pem).expect("write");
            let out = std::process::Command::new("openssl").args(["x509", "-in", path.to_str().unwrap(), "-noout", "-subject"]).output().expect("run openssl");
            let ok = out.status.success();
            let err = String::from_utf8_lossy(&out.stderr).to_string();
            if !ok { eprintln!("DEBUG kept failing variant: {}", path.display()); } else { std::fs::remove_file(&path).ok(); }
            assert!(ok, "variant {name} rejected by openssl: {err}");
        }
    }
}