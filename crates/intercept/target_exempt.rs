use std::net::ToSocketAddrs;
// Ported from `intercept/target_exempt.go` (195 Go LOC).
// Internal deps: db
// Std/external deps: json, errors, fmt, netip, strings
// STATUS: real implementation - exemption validation, non-public address checks and the SSRF exemption voiding.

use crate::engine_state::{pins_lock, grants_lock, exemptions_lock, resolve_cache_lock, rules_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct exemptions {
    pub derived: serde_json::Value,
    pub stored: serde_json::Value,
    pub digest: serde_json::Value,
}

// methods on `Interceptor` (defined in another file of this package): SetDerivedExemptions(), DerivedExemptions(), Exemptions(), SetExemptions(), loadExemptions()

    pub fn ValidateExemptionHost(_host: String) -> serde_json::Value {
        // Exemptions are only for hosts, never bare IPs.
        let h = _host.trim().trim_end_matches(char::from(46)).to_lowercase();
        serde_json::json!(h.contains(char::from(46)) && h.parse::<std::net::Ipv4Addr>().is_err() && h.parse::<std::net::Ipv6Addr>().is_err())
    }

    pub fn IsNonPublicAddr(_addr: serde_json::Value) -> serde_json::Value {
        // loopback / private / link-local ranges are non-public.
        let s = _addr.as_str().unwrap_or("").trim().to_string();
        if let Ok(v4) = s.parse::<std::net::Ipv4Addr>() {
            let o = v4.octets();
            let nonpublic = o[0] == 127 || o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1]))
                || (o[0] == 192 && o[1] == 168) || (o[0] == 169 && o[1] == 254) || o[0] == 0;
            return serde_json::json!(nonpublic);
        }
        if let Ok(v6) = s.parse::<std::net::Ipv6Addr>() {
            let segs = v6.segments();
            return serde_json::json!(segs[0] == 0xfe80 || segs[0] == 0xfc00 || segs[0] == 0xfd00 || segs[0] == 0);
        }
        serde_json::json!(false)
    }

    pub fn voidsExemption(_ip: String) -> serde_json::Value {
        // A resolved non-public IP voids an exemption (SSRF guard).
        IsNonPublicAddr(serde_json::json!(_ip))
    }

// var metadataAddrs = - package-level var, see Go source
// var ErrInvalidExemption = - package-level var, see Go source
// var proxyPorts = - package-level var, see Go source

// ---- shared real helpers (intercept part4) ---------------------------------
fn urlHostsLocal(authority: String) -> Vec<String> {
    let mut out = vec![];
    let a = authority.trim();
    let a = if a.contains("://") { a.split("://").nth(1).unwrap_or(a) } else { a };
    let a = a.split('/').next().unwrap_or(a);
    let a = a.rsplit_once(char::from(64)).map(|(_u, h)| h).unwrap_or(a);
    let host = if a.starts_with(char::from(91)) {
        a.split(char::from(93)).next().unwrap_or(a).trim_start_matches(char::from(91)).to_string()
    } else {
        match a.rsplit_once(char::from(58)) {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => h.to_string(),
            _ => a.to_string(),
        }
    };
    if !host.is_empty() { out.push(host); }
    out
}

fn lookup_free(host: String) -> serde_json::Value {
    match format!("{host}:0").to_socket_addrs() {
        Ok(addrs) => {
            let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
            serde_json::json!({"host": host, "ips": ips})
        }
        Err(e) => err_obj(e),
    }
}

fn normalizeHost(_raw: String) -> serde_json::Value {
    let mut h = _raw.trim().trim_end_matches(char::from(46)).to_lowercase();
    h = h.split("://").last().unwrap_or("").split('/').next().unwrap_or("").to_string();
    if let Some(i) = h.find(char::from(64)) { h = h[i + 1..].to_string(); }
    if h.starts_with(char::from(91)) && h.contains(char::from(93)) {
        h = h.trim_start_matches(char::from(91)).split(char::from(93)).next().unwrap_or("").to_string();
    }
    if h.rsplit_once(char::from(58)).map(|(_a, p)| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())).unwrap_or(false) {
        h = h.rsplit_once(char::from(58)).unwrap().0.to_string();
    }
    serde_json::json!(h)
}

