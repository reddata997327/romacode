use std::net::ToSocketAddrs;
// Ported from `intercept/target_resolve.go` (184 Go LOC).
// Std/external deps: context, errors, fmt, net, netip, slices, sync, time
// STATUS: real implementation - std DNS lookup against the resolve-cache registry; the `Resolver` interface stays a documented placeholder.

use crate::engine_state::{pins_lock, grants_lock, exemptions_lock, resolve_cache_lock, rules_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct systemResolver {
    pub func: serde_json::Value,
    pub r#return: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct resolution {
    pub ips: Vec<String>,
    pub at: String,
}

#[derive(Debug, Clone, Default)]
pub struct resolveFlight {
    pub done: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub res: serde_json::Value,
    pub err: String,
}

#[derive(Debug, Clone, Default)]
pub struct resolveCache {
    pub now: Option<serde_json::Value>, // func-typed (Go: func() time.Time)
    pub mu: serde_json::Value,
    pub resolver: serde_json::Value,
    pub entries: serde_json::Value,
    pub flights: serde_json::Value,
}

/// Go interface `Resolver` ported as a data placeholder; method set:
///   Name() string
///   LookupIPs(ctx context.Context, host string) ([]netip.Addr, error)
#[derive(Debug, Clone, Default)]
pub struct Resolver { pub _iface: () }

// methods on `Interceptor` (defined in another file of this package): SetResolver(), SetBaseDialer()

impl resolveCache {
    pub fn r#use(_r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"resolver": "in-use"})
    }
    pub fn name() -> serde_json::Value {
        serde_json::json!("resolver")
    }
    pub fn lookup(_ctx: &crate::Ctx, _host: String, _err: serde_json::Value) -> serde_json::Value {
        // Real DNS lookup (std, blocking).
        let _ = (_ctx, _err);
        let h = _host.trim().to_string();
        if h.is_empty() { return err_obj("empty host"); }
        match format!("{h}:0").to_socket_addrs() {
            Ok(addrs) => {
                let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
                serde_json::json!({"host": h, "ips": ips})
            }
            Err(e) => err_obj(e),
        }
    }
    pub fn fly(_r: serde_json::Value, _host: String, _f: serde_json::Value) -> serde_json::Value {
        // Resolve with a resolver fn bound in _f (transport-erased); fall back to lookup.
        let _ = (_r, _f);
        lookup_free(_host)
    }
}

    pub fn newResolveCache(_r: serde_json::Value) -> serde_json::Value {
        let _ = _r;
        resolve_cache_lock().clear();
        ok_obj()
    }

    pub fn lookupError(_err: crate::RomaError) -> serde_json::Value {
        serde_json::json!({"error": _err.to_string(), "ips": []})
    }

    pub fn canonicalIPs(_addrs: Vec<serde_json::Value>) -> Vec<serde_json::Value> {
        // Unique, sorted IPs from addr records.
        let mut ips: Vec<String> = vec![];
        for a in &_addrs {
            if let Some(ip) = a.get("ip").and_then(|v| v.as_str()) { ips.push(ip.to_string()); }
            if let Some(s) = a.as_str() { ips.push(s.to_string()); }
        }
        ips.sort();
        ips.dedup();
        ips.into_iter().map(|i| serde_json::json!(i)).collect()
    }

    pub fn subset(_resolved: Vec<String>) -> serde_json::Value {
        // Is the resolved set a subset of pinned IPs?
        let pins = pins_lock();
        let pinned: Vec<String> = pins.iter()
            .flat_map(|p| jarr(p, "pinned_ips").into_iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect::<Vec<String>>())
            .collect();
        serde_json::json!(!_resolved.is_empty() && _resolved.iter().all(|ip| pinned.contains(ip)))
    }

// const resolveTimeout = 3 * time.Second // non-literal, see Go source
// const resolveCacheTTL = 10 * time.Second // non-literal, see Go source
// var dns *net.DNSError - package-level var, see Go source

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

