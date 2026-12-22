//! netx — IP/CIDR/email/URL helpers, xorshift RNG, and UTC timestamp formatting
//! (no chrono dependency).

use std::io;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpStream};
use std::time::Duration;
use std::time::{SystemTime, UNIX_EPOCH};

/// Current unix time in seconds.
pub fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Format unix seconds as ISO-8601 UTC (civil-from-days algorithm).
pub fn iso_utc(secs: u64) -> String {
    let days = (secs / 86400) as i64;
    let rem = secs % 86400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Howard Hinnant's civil_from_days
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}Z")
}

/// ISO-8601 UTC timestamp for "now".
pub fn iso_now() -> String {
    iso_utc(unix_now())
}

/// Parse "10.0.0.0/24" style CIDR (v4 or v6) into every address (capped).
pub fn iter_cidr(cidr: &str, cap: usize) -> Vec<IpAddr> {
    let (addr, plen) = match cidr.split_once('/') {
        Some((a, p)) => (a.trim(), p.trim().parse::<u8>().unwrap_or(255)),
        None => return vec![], // bare host handled elsewhere
    };
    match addr.parse::<Ipv4Addr>() {
        Ok(v4) => {
            let net = u32::from(v4);
            let p = plen.min(32);
            let mask = if p == 0 { 0 } else { !0u32 << (32 - p) };
            let base = net & mask;
            let count = 1u64 << (32 - p) as u64;
            let mut out = Vec::new();
            for i in 0..count.min(cap as u64) {
                out.push(IpAddr::V4(Ipv4Addr::from((base + i as u32) as u32)));
            }
            out
        }
        Err(_) => match addr.parse::<Ipv6Addr>() {
            Ok(v6) => {
                let p = plen.min(128);
                let count = 1u128 << (128 - p);
                let base = u128::from_be_bytes(v6.octets()) & !((1u128 << (128 - p)) - 1);
                let mut out = Vec::new();
                for i in 0..count.min(cap as u128) {
                    out.push(IpAddr::V6(Ipv6Addr::from(((base + i) as u128).to_be_bytes())));
                }
                out
            }
            Err(_) => vec![],
        },
    }
}

/// Roughly valid hostname check.
pub fn is_hostname(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 253
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.' || c == '_')
        && !s.starts_with('-')
        && !s.ends_with('-')
}

/// Email shape inference: returns (local, domain) if plausible.
pub fn split_email(e: &str) -> Option<(String, String)> {
    let (l, d) = e.split_once('@')?;
    if l.is_empty() || d.is_empty() || !d.contains('.') {
        return None;
    }
    Some((l.to_string(), d.to_string()))
}

/// Split a URL into (scheme, host, port, path) — minimal, no URL crate.
pub fn split_url(url: &str) -> (String, String, u16, String) {
    let (scheme, rest0) = match url.split_once("://") {
        Some((s, r)) => (s.to_string(), r.to_string()),
        None => ("http".to_string(), url.to_string()),
    };
    let default = if scheme == "https" { 443 } else { 80 };
    let (authority, path) = match rest0.find('/') {
        Some(i) => (rest0[..i].to_string(), rest0[i..].to_string()),
        None => (rest0.clone(), "/".to_string()),
    };
    let authority = authority.split('@').last().unwrap_or(&authority).to_string();
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => {
            (h.to_string(), p.parse().unwrap_or(default))
        }
        _ => (authority, default),
    };
    (scheme, host, port, path)
}

/// A bounded TCP connect: resolve the first address and dial it with an
/// explicit timeout, so a filtered/blocked target degrades the tool to its
/// unreachable note instead of hanging for the kernel's ~2-minute TCP timeout.
pub fn connect_bounded(addr: impl std::net::ToSocketAddrs, ms: u64) -> io::Result<TcpStream> {
    let Some(sa) = addr.to_socket_addrs()?.next() else {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "no address resolved"));
    };
    TcpStream::connect_timeout(&sa, Duration::from_millis(ms))
}

/// Join a base URL and a possibly-relative link.
pub fn join_url(base: &str, link: &str) -> String {
    if link.starts_with("http://") || link.starts_with("https://") {
        return link.to_string();
    }
    let (scheme, host, port, bpath) = split_url(base);
    if link.starts_with('/') {
        return format!("{scheme}://{host}:{port}{link}");
    }
    if link.starts_with('?') || link.starts_with('#') {
        return format!("{scheme}://{host}:{port}{bpath}{link}");
    }
    let dir = match bpath.rfind('/') {
        Some(i) => &bpath[..=i],
        None => "/",
    };
    let mut cur = dir.to_string();
    for seg in link.split('/') {
        match seg {
            "." => {}
            ".." => {
                // Pop one directory level; `..` at the root stays at the root.
                if cur.rfind('/').map(|i| i > 0).unwrap_or(false) {
                    cur.pop();
                    let cut = cur.rfind('/').map(|i| i + 1).unwrap_or(0);
                    cur.truncate(cut.max(1));
                }
            }
            s => {
                if !cur.ends_with('/') {
                    cur.push('/');
                }
                cur.push_str(s);
            }
        }
    }
    format!("{scheme}://{host}:{port}{cur}")
}

/// xorshift64* RNG for reproducible sampling/payload generation.
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 { 0 } else { self.next_u64() % n }
    }
    pub fn f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// Extract attribute value from an HTML-ish tag string.
pub fn tag_attr(tag: &str, name: &str) -> Option<String> {
    for pat in [format!("{name}=\""), format!("{name}='"), format!("{name}=")] {
        if let Some(i) = tag.to_lowercase().find(&pat.to_lowercase()) {
            let rest = &tag[i + pat.len()..];
            let endq = rest.chars().next()?;
            let val = if endq == '"' || endq == '\'' {
                rest[1..].split(endq).next().unwrap_or("").to_string()
            } else {
                rest.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("").to_string()
            };
            return Some(val);
        }
    }
    None
}
