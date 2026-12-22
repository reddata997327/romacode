// Ported from `intercept/target.go` (241 Go LOC).
// Std/external deps: netip, url, strconv, strings, idna
// STATUS: real implementation - target normalisation plus hostname/IPv4-form validation.

use crate::engine_state::{leases_lock, baselines_lock, clock_override, guard_enabled_lock, guard_ttl_lock, ctx_actor_lock, ctx_guard_lock, ctx_review_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct Target {
    pub Kind: serde_json::Value,
    pub Host: serde_json::Value,
    pub Port: serde_json::Value,
}

    pub fn NormalizeTarget(_t: serde_json::Value) -> serde_json::Value {
        // Normalise a target {host, port} record.
        let host = normalizeHost(jstr(&_t, "host")).as_str().unwrap_or("").to_string();
        let port = ji64(&_t, "port");
        serde_json::json!({"host": host, "port": port, "valid": !host.is_empty()})
    }

    pub fn toLowerFast(_s: String) -> serde_json::Value {
        serde_json::json!(_s.chars().map(|c| c.to_ascii_lowercase()).collect::<String>())
    }

    pub fn isPlainLowerASCIIHost(_h: String) -> serde_json::Value {
        serde_json::json!(!_h.is_empty() && _h.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == char::from(46) || c == char::from(45)))
    }

    pub fn normalizeHost(_raw: String) -> serde_json::Value {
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

    pub fn parseIPv4Forms(_s: serde_json::Value) -> serde_json::Value {
        // Parse dotted/hex/int IPv4 forms.
        let s = _s.as_str().unwrap_or("").trim().to_string();
        if let Ok(v4) = s.parse::<std::net::Ipv4Addr>() { return serde_json::json!({"ip": v4.to_string(), "form": "dotted"}); }
        if let Ok(n) = s.parse::<u32>() {
            let ip = std::net::Ipv4Addr::from(n);
            return serde_json::json!({"ip": ip.to_string(), "form": "integer"});
        }
        if let Ok(n) = u32::from_str_radix(s.trim_start_matches("0x"), 16) {
            let ip = std::net::Ipv4Addr::from(n);
            return serde_json::json!({"ip": ip.to_string(), "form": "hex"});
        }
        err_obj("not an ipv4 form")
    }

    pub fn validHostname(_h: String) -> serde_json::Value {
        let h = _h.trim().trim_end_matches(char::from(46)).to_lowercase();
        if h.is_empty() || h.len() > 253 { return serde_json::json!(false); }
        serde_json::json!(h.split(char::from(46)).all(|l| !l.is_empty() && l.len() <= 63 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == char::from(45))))
    }

pub const TargetDomain: &str = "domain";
pub const TargetIP: &str = "ip";
pub const TargetCIDR: &str = "cidr";
// var schemePorts = - package-level var, see Go source
// var hostProfile = - package-level var, see Go source
// var ok bool - package-level var, see Go source
// var parts [4]string - package-level var, see Go source
// var v uint64 - package-level var, see Go source
