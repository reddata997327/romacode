//! tlsx — hand-rolled TLS probes: protocol-version detection, ServerHello
//! parsing, certificate capture, and a minimal X.509 DER walker.
//! Pure std — no TLS library dependency. Real (unauthenticated) handshake only:
//! sufficient for cert/version fingerprinting without client certificates.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

const CT_HANDSHAKE: u8 = 22;
const CT_ALERT: u8 = 21;
const HS_SERVER_HELLO: u8 = 2;
const HS_CERTIFICATE: u8 = 11;

/// Build a TLS ClientHello for `ver` (0x0301 TLS1.0 … 0x0304 TLS1.3).
/// TLS1.2-style always; servers of higher versions accept the downgrade leg.
pub fn client_hello_bytes(port: u16) -> Vec<u8> {
    client_hello_for(0x0303, port)
}

fn client_hello_for(version: u16, _port: u16) -> Vec<u8> {
    let mut rng = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(12345);
    let mut random = [0u8; 32];
    for r in random.iter_mut() {
        rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
        *r = (rng & 0xff) as u8;
    }
    let mut session = [0u8; 32];
    for r in session.iter_mut() { *r = 0; }

    let mut suites: Vec<u16> = vec![
        0x1301, 0x1302, 0x1303,             // TLS 1.3 suites
        0xc02b, 0xc02f, 0xc02c, 0xc030,     // ECDHE ECDSA/RSA AES GCM
        0x009e, 0x009f, 0x00c4,             // DHE
        0x003c, 0x003d,                     // AES128 SHA256
        0x002f, 0x0035, 0x000a, 0x0005, 0x0004, // legacy RSA
        0x00ff,                             // renegotiation SCSV
    ];
    suites.sort_unstable();

    let mut exts: Vec<u8> = Vec::new();
    // server_name
    let sni = b"probe.local";
    let mut sni_body = Vec::new();
    sni_body.extend_from_slice(&(sni.len() as u16 + 3).to_be_bytes());
    sni_body.push(0);
    sni_body.extend_from_slice(&(sni.len() as u16).to_be_bytes());
    sni_body.extend_from_slice(sni);
    exts.extend_from_slice(&[0x00, 0x00]);
    exts.extend_from_slice(&(sni_body.len() as u16).to_be_bytes());
    exts.extend_from_slice(&sni_body);
    // supported_versions (advertise 1.0–1.3)
    let mut sv = vec![3u8]; // length of list = 2*n
    for v in [0x0304u16, 0x0303, 0x0302, 0x0301] { sv.extend_from_slice(&v.to_be_bytes()); }
    sv[0] = 8;
    exts.extend_from_slice(&[0x00, 0x2b]);
    exts.extend_from_slice(&(sv.len() as u16).to_be_bytes());
    exts.extend_from_slice(&sv);
    // supported_groups
    exts.extend_from_slice(&[0x00, 0x0a, 0x00, 0x0a, 0x00, 0x08, 0x00, 0x1d, 0x00, 0x17, 0x00, 0x18, 0x00, 0x19]);
    // signature_algorithms
    exts.extend_from_slice(&[0x00, 0x0d, 0x00, 0x14, 0x00, 0x12, 0x04, 0x03, 0x05, 0x03, 0x06, 0x03, 0x08, 0x04, 0x08, 0x05, 0x08, 0x06, 0x04, 0x01, 0x05, 0x01, 0x06, 0x01, 0x02, 0x01]);
    // ec_point_formats
    exts.extend_from_slice(&[0x00, 0x0b, 0x00, 0x02, 0x01, 0x00]);

    let mut body = Vec::new();
    body.extend_from_slice(&version.to_be_bytes());
    body.extend_from_slice(&random);
    body.push(32);
    body.extend_from_slice(&session);
    body.push((suites.len() * 2) as u8);
    for s in &suites { body.extend_from_slice(&s.to_be_bytes()); }
    body.extend_from_slice(&[0x01, 0x00]); // no compression
    body.extend_from_slice(&(exts.len() as u16).to_be_bytes());
    body.extend_from_slice(&exts);

    let mut hs = Vec::new();
    hs.push(HS_SERVER_HELLO /*placeholder type 1 actually ClientHello*/);
    hs[0] = 1; // ClientHello
    let l = body.len();
    hs.push((l >> 16) as u8);
    hs.push((l >> 8) as u8);
    hs.push(l as u8);
    hs.extend_from_slice(&body);

    let mut rec = Vec::new();
    rec.push(CT_HANDSHAKE);
    rec.extend_from_slice(&[0x03, 0x01]); // outer record version TLS1.0 (compat)
    rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    rec.extend_from_slice(&hs);
    rec
}

/// Legacy-style ClientHello (client_version fixed, no supported_versions ext).
pub fn legacy_hello(version: u16) -> Vec<u8> {
    let mut rng = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(999);
    let mut random = [0u8; 32];
    for r in random.iter_mut() {
        rng ^= rng << 13; rng ^= rng >> 7; rng ^= rng << 17;
        *r = (rng & 0xff) as u8;
    }
    let suites: [u16; 6] = [0x002f, 0x0035, 0x000a, 0x003c, 0x009e, 0x00ff];
    let mut body = Vec::new();
    body.extend_from_slice(&version.to_be_bytes());
    body.extend_from_slice(&random);
    body.push(0); // empty session id
    body.push((suites.len() * 2) as u8);
    for s in &suites { body.extend_from_slice(&s.to_be_bytes()); }
    body.extend_from_slice(&[0x01, 0x00]);
    let mut hs = vec![1u8];
    let l = body.len();
    hs.push((l >> 16) as u8); hs.push((l >> 8) as u8); hs.push(l as u8);
    hs.extend_from_slice(&body);
    let mut rec = Vec::new();
    rec.push(CT_HANDSHAKE);
    rec.extend_from_slice(&[0x03, 0x01]);
    rec.extend_from_slice(&(hs.len() as u16).to_be_bytes());
    rec.extend_from_slice(&hs);
    rec
}

pub struct TlsProbe {
    pub negotiated_version: Option<u16>,
    pub cipher: Option<u16>,
    pub cert_der: Option<Vec<u8>>,
    pub alert: Option<String>,
}

fn read_record(sock: &mut TcpStream, timeout_ms: u64) -> Option<(u8, Vec<u8>)> {
    sock.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(200)))).ok();
    let mut hdr = [0u8; 5];
    sock.read_exact(&mut hdr).ok()?;
    let len = u16::from_be_bytes([hdr[3], hdr[4]]) as usize;
    if len > 20_000 { return None; }
    let mut body = vec![0u8; len];
    sock.read_exact(&mut body).ok()?;
    Some((hdr[0], body))
}

fn parse_handshake(body: &[u8]) -> Option<(u8, Vec<u8>)> {
    if body.len() < 4 { return None; }
    let t = body[0];
    let l = ((body[1] as usize) << 16) | ((body[2] as usize) << 8) | body[3] as usize;
    Some((t, body[4..4 + l.min(body.len() - 4)].to_vec()))
}

/// Probe a TLS service: attempt full handshake, capture version/cipher/cert.
pub fn probe(host: &str, port: u16, timeout_ms: u64) -> Result<TlsProbe, String> {
    probe_with(host, port, timeout_ms, 0x0303)
}

/// Probe with a specific ClientHello.client_version and no supported_versions
/// extension — used to test legacy TLS acceptance (1.0/1.1).
pub fn probe_with(host: &str, port: u16, timeout_ms: u64, client_version: u16) -> Result<TlsProbe, String> {
    let addrs: Vec<_> = (host, port).to_socket_addrs().map_err(|e| e.to_string())?.collect();
    let addr = *addrs.first().ok_or("no address")?;
    let mut sock = TcpStream::connect_timeout(&addr, Duration::from_millis(timeout_ms.max(200)))
        .map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_millis(timeout_ms.max(500)))).ok();
    sock.set_write_timeout(Some(Duration::from_millis(timeout_ms.max(500)))).ok();

    let hello = if client_version == 0x0303 {
        client_hello_for(0x0303, port)
    } else {
        legacy_hello(client_version)
    };
    sock.write_all(&hello).map_err(|e| e.to_string())?;

    let mut out = TlsProbe { negotiated_version: None, cipher: None, cert_der: None, alert: None };
    // read up to a few records: ServerHello (+Certificate)
    for _ in 0..6 {
        let Some((ct, body)) = read_record(&mut sock, 2500) else {
            break;
        };
        match ct {
            CT_ALERT => {
                if body.len() >= 2 {
                    out.alert = Some(match body[1] {
                        0x28 => "handshake_failure".into(),
                        0x2f => "illegal_parameter".into(),
                        0x46 => "protocol_version".into(),
                        0x0a => "unexpected_message".into(),
                        other => format!("alert_{other:02x}"),
                    });
                }
                break;
            }
            CT_HANDSHAKE => {
                if let Some((ht, hs)) = parse_handshake(&body) {
                    match ht {
                        HS_SERVER_HELLO => {
                            if hs.len() > 4 {
                                out.negotiated_version = Some(u16::from_be_bytes([hs[0], hs[1]]));
                                // body: version(2) random(32) sid_len(1) sid cipher(2)
                                if hs.len() > 35 {
                                    let sid_len = hs[34] as usize;
                                    let cpos = 35 + sid_len;
                                    if hs.len() >= cpos + 2 {
                                        out.cipher = Some(u16::from_be_bytes([hs[cpos], hs[cpos + 1]]));
                                    }
                                }
                            }
                        }
                        HS_CERTIFICATE => {
                            out.cert_der = first_certificate(&hs);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if out.cert_der.is_some() { break; }
    }
    Ok(out)
}

/// Extract the first certificate DER from a Certificate handshake body:
/// [3-byte total len][3-byte cert len][der]…
fn first_certificate(body: &[u8]) -> Option<Vec<u8>> {
    if body.len() < 3 { return None; }
    let clen = ((body[0] as usize) << 16) | ((body[1] as usize) << 8) | body[2] as usize;
    if body.len() < 3 + 3 || clen == 0 { return None; }
    let der_len = ((body[3] as usize) << 16) | ((body[4] as usize) << 8) | body[5] as usize;
    let start = 6;
    if body.len() < start + der_len || der_len == 0 { return None; }
    Some(body[start..start + der_len].to_vec())
}

// ---------------- minimal X.509 DER walker ----------------

#[derive(Debug, Clone, Default)]
pub struct CertInfo {
    pub subject_cn: String,
    pub subject_o: String,
    pub issuer_cn: String,
    pub issuer_o: String,
    pub sans: Vec<String>,
    pub not_before: String,
    pub not_after: String,
    pub serial_hex: String,
    pub key_bits: u32,
}

fn der_read_tlv(buf: &[u8], pos: usize) -> Option<(u8, usize, usize, usize)> {
    // returns (tag, header_len, content_start, content_len)
    if pos >= buf.len() { return None; }
    let tag = buf[pos];
    let mut i = pos + 1;
    if i >= buf.len() { return None; }
    let len0 = buf[i];
    i += 1;
    let (len, hdr) = if len0 & 0x80 == 0 {
        (len0 as usize, 1)
    } else {
        let n = (len0 & 0x7f) as usize;
        if n == 0 || n > 4 || i + n > buf.len() { return None; }
        let mut l = 0usize;
        for k in 0..n { l = (l << 8) | buf[i + k] as usize; }
        (l, n + 1)
    };
    let cs = pos + 1 + hdr;
    Some((tag, hdr, cs, len))
}

fn der_children(buf: &[u8], cs: usize, len: usize) -> Vec<(u8, usize, usize, usize)> {
    let mut out = Vec::new();
    let mut p = cs;
    let end = cs + len;
    while p < end {
        let Some(t) = der_read_tlv(buf, p) else { break };
        out.push(t);
        p = t.2 + t.3;
    }
    out
}

fn der_string(buf: &[u8], t: (u8, usize, usize, usize)) -> String {
    String::from_utf8_lossy(&buf[t.2..(t.2 + t.3).min(buf.len())]).into_owned()
}

/// Walk a certificate DER into a CertInfo (best-effort; real parsing).
pub fn parse_cert(der: &[u8]) -> Option<CertInfo> {
    let top = der_read_tlv(der, 0)?;
    // Certificate ::= SEQUENCE { tbs, sigAlg, sigValue }
    let cert = der_read_tlv(der, top.2)?;
    let tbs = der_read_tlv(der, cert.2)?;
    let kids = der_children(der, tbs.2, tbs.3);
    if kids.len() < 6 { return None; }
    let mut info = CertInfo::default();
    // [0] serial (tag 0xA0 class-context? actually serial is INTEGER inside optional version [0])
    let mut idx = 0;
    if kids[0].0 == 0xA0 {
        // version wrapper; serial is next
        idx = 1;
    }
    info.serial_hex = crate::textx::hex_encode(&der[kids[idx].2..(kids[idx].2 + kids[idx].3).min(der.len())]);
    // sig alg
    idx += 1;
    // issuer Name
    let issuer = kids[idx];
    let (cn, o) = parse_name(der, issuer);
    info.issuer_cn = cn;
    info.issuer_o = o;
    // validity
    idx += 1;
    let validity = der_children(der, kids[idx].2, kids[idx].3);
    if validity.len() >= 2 {
        info.not_before = der_string(der, validity[0]);
        info.not_after = der_string(der, validity[1]);
    }
    // subject
    idx += 1;
    let subject = kids[idx];
    let (cn, o) = parse_name(der, subject);
    info.subject_cn = cn;
    info.subject_o = o;
    // SPKI
    idx += 1;
    if idx < kids.len() {
        let spki_raw = &der[kids[idx].2..(kids[idx].2 + kids[idx].3).min(der.len())];
        info.key_bits = guess_key_bits(spki_raw);
    }
    // extensions: optional [3] after SPKI
    if let Some(k) = kids.get(idx + 1) {
        if k.0 == 0xA3 {
            info.sans = parse_sans(der, *k);
        }
    }
    Some(info)
}

fn parse_name(der: &[u8], name_tlv: (u8, usize, usize, usize)) -> (String, String) {
    // walk RDNSequence: OID 55 04 03 = CN, 55 04 0a = O, value immediately after
    let mut cn = String::new();
    let mut o = String::new();
    for rdn in der_children(der, name_tlv.2, name_tlv.3) {
        let kids = der_children(der, rdn.2, rdn.3);
        if kids.len() >= 2 {
            let oid = &der[kids[0].2..(kids[0].2 + kids[0].3).min(der.len())];
            let val = der_string(der, kids[1]);
            if oid == [0x55, 0x04, 0x03] && cn.is_empty() { cn = val.clone(); }
            if oid == [0x55, 0x04, 0x0a] && o.is_empty() { o = val; }
        }
    }
    (cn, o)
}

fn parse_sans(der: &[u8], exts_tlv: (u8, usize, usize, usize)) -> Vec<String> {
    let mut sans = Vec::new();
    for ext in der_children(der, exts_tlv.2, exts_tlv.3) {
        let kids = der_children(der, ext.2, ext.3);
        if kids.len() >= 2 {
            let oid = &der[kids[0].2..(kids[0].2 + kids[0].3).min(der.len())];
            if oid == [0x55, 0x1d, 0x11] && kids.len() >= 3 {
                // SAN — walk GeneralNames
                let gns = der_children(der, kids[2].2, kids[2].3);
                for gn in gns {
                    if gn.0 == 0x81 || gn.0 == 0x82 {
                        sans.push(String::from_utf8_lossy(&der[gn.2..(gn.2 + gn.3).min(der.len())]).into_owned());
                    }
                }
            }
        }
    }
    sans
}

fn guess_key_bits(spki: &[u8]) -> u32 {
    // Look for RSA modulus INTEGER length inside the BIT STRING key
    let mut bits = 0;
    for i in 0..spki.len().saturating_sub(3) {
        if spki[i] == 0x02 && spki[i + 1] > 0x80 {
            let n = (spki[i + 1] & 0x7f) as usize;
            if n >= 8 && n <= 12 && i + 2 + n <= spki.len() {
                let l = ((n) as u32) * 8 - 8; // subtract leading zero byte convention
                if l == 2040 || l == 4088 || l == 1016 { return l + 8; }
                bits = l + 8;
            }
        }
    }
    bits
}

/// Convenience: version string.
pub fn version_str(v: u16) -> &'static str {
    match v {
        0x0300 => "SSL3.0",
        0x0301 => "TLS1.0",
        0x0302 => "TLS1.1",
        0x0303 => "TLS1.2",
        0x0304 => "TLS1.3",
        _ => "unknown",
    }
}
