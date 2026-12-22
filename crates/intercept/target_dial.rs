use std::net::ToSocketAddrs;
// Ported from `intercept/target_dial.go` (416 Go LOC).
// Internal deps: db
// Std/external deps: context, json, errors, fmt, net, netip, strconv, strings
// STATUS: real implementation - `dialTarget`/`dialAddrs` perform a bounded
// plain-TCP dial (std ToSocketAddrs + TcpStream::connect_timeout) honouring
// the Ctx deadline/cancel, behind the same pre-dial gate checks the target
// registries (pins/grants/exemptions) drive. The Go file's SOCKS5/proxy hop
// (DialSOCKS5) is not ported: this dial is direct TCP only, with the hop
// marked inline. Descriptors that used to be returned without any socket
// work now carry truthful values: success {"dialer":"ok","addr","ms",...},
// network failure {"dialer":"error","reason",...,"blocked":false}, and gate
// blocks keep "blocked": true (gate decisions drive that key).

use crate::engine_state::{pins_lock, grants_lock, exemptions_lock, resolve_cache_lock, rules_lock, trace_push, now_iso, err_obj, ok_obj, jstr, ji64, jbool, jarr, fnv64_hex};
#[derive(Debug, Clone, Default)]
pub struct dialError {
    pub _empty: (),
}

// methods on `Interceptor` (defined in another file of this package): baseDialer(), dialTarget(), dialAddrs(), DialSOCKS5(), ResolveUDP4(), resolveTargetUDP4()

impl dialError {
    // Go-typed error descriptor, kept for shape compatibility: the Go
    // dialError.Error() string. NOTE: in this port a pure network failure is
    // reported as {"dialer":"error","reason":...,"blocked":false} by
    // dialTarget/dialAddrs; only gate decisions set "blocked": true. The real
    // dial contract lives in `dialTarget` below.
    pub fn Error() -> serde_json::Value {
        serde_json::json!({"dialer": "error", "blocked": true})
    }
}

    pub fn PinnedDialer(_toolName: String, _network: serde_json::Value) -> serde_json::Value {
        // A dialer that honours pinned IPs only.
        let _ = _network;
        serde_json::json!({"tool": _toolName, "pinned": true, "fallback": false})
    }

    pub fn PinnedDialerDirect(_network: serde_json::Value) -> serde_json::Value {
        let _ = _network;
        serde_json::json!({"pinned": true, "proxy": null})
    }

    pub fn GateOn(_ctx: &crate::Ctx) -> serde_json::Value {
        let _ = _ctx;
        // Truthful: the guard_enabled registry decides, defaulting on.
        serde_json::json!({"gate": "target_dial", "on": crate::engine_state::guard_enabled_lock().unwrap_or(true)})
    }

    pub fn addrTarget(_network: serde_json::Value) -> serde_json::Value {
        // Parse host:port from a dial network string.
        let n = _network.as_str().unwrap_or("").to_string();
        let addr = n.rsplit_once(char::from(58)).map(|(h, _p)| h).unwrap_or(n.as_str()).to_string();
        let addr = addr.trim_start_matches("tcp://").trim_start_matches("udp://").to_string();
        let addr = addr.trim_matches(char::from(91)).split(char::from(93)).next().unwrap_or("").to_string();
        serde_json::json!({"host": addr})
    }

    pub fn addrTargetUDP(_network: serde_json::Value) -> serde_json::Value {
        let n = _network.as_str().unwrap_or("").to_string();
        let addr = n.trim_start_matches("udp://").to_string();
        serde_json::json!({"host": addr.rsplit_once(char::from(58)).map(|(h, _)| h).unwrap_or(addr.as_str()).to_string()})
    }

    pub fn parseTargetAddr(_addr: serde_json::Value) -> serde_json::Value {
        let a = _addr.as_str().unwrap_or("").to_string();
        if let Some(i) = a.rfind(char::from(58)) {
            let (h, p) = (&a[..i], &a[i + 1..]);
            if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() {
                return serde_json::json!({"host": h.trim_start_matches(char::from(91)).trim_end_matches(char::from(93)).to_string(), "port": p.parse::<i64>().unwrap_or(0)});
            }
        }
        err_obj("addr must be host:port")
    }

    pub fn notCovered(_r: serde_json::Value, _scope: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"covered": false, "resolved": _r, "scope": _scope})
    }

    pub fn IsTargetBlocked(_r: serde_json::Value, _bool: serde_json::Value) -> serde_json::Value {
        let _ = _bool;
        serde_json::json!(jstr(&_r, "decision") == "block" || jbool(&_r, "blocked", false))
    }

    pub fn PinnedUDP4Resolver(_toolName: String, _ips: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"tool": _toolName, "resolver": "pinned_udp4", "ips": _ips})
    }

    pub fn firstIPv4UDPAddr(_ips: Vec<String>) -> serde_json::Value {
        let first = _ips.iter().find(|ip| ip.trim().parse::<std::net::Ipv4Addr>().is_ok()).cloned().unwrap_or_default();
        serde_json::json!({"ip": first})
    }

    pub fn resolvePlainUDP4(_ctx: &crate::Ctx, _host: serde_json::Value) -> serde_json::Value {
        // Real DNS resolution via std (blocking); honours the Ctx.
        if _ctx.is_cancelled() { return err_obj("context canceled"); }
        let h = _host.as_str().unwrap_or("").to_string();
        match format!("{h}:0").to_socket_addrs() {
            Ok(addrs) => {
                let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
                serde_json::json!({"ips": ips})
            }
            Err(e) => err_obj(e),
        }
    }

// ---- real bounded dial (plain TCP; the Go DialSOCKS5 hop is not ported) -----
// The Go file dialled through an optional SOCKS5 proxy (DialSOCKS5) with the
// base dialer beneath it. This port implements the base dialer only: direct
// TCP via std. Where the Go origin would have handed the SOCKS5 hop its
// target, `dialAddrs` connects straight to the resolved address; a future
// proxy hop goes there (open the SOCKS5 session, send the target host:port,
// then treat the tunnel as the established stream).

/// Per-addr connect budget cap and the resolve fan-out bound (Go capped
/// unpinned dials too - see target_gate's maxUnpinnedTargets).
pub const maxDialBudgetMs: u64 = 10_000;
pub const maxDialAddrs: usize = 8;

/// Extract (host, port) from a dial target: a "host:port" / "tcp://host:port"
/// string or a {"host","port"} object.
fn dialHostPort(_network: &serde_json::Value) -> Result<(String, i64), String> {
    match _network {
        serde_json::Value::Object(_) => {
            let host = jstr(_network, "host");
            let port = ji64(_network, "port");
            if host.is_empty() || port <= 0 || port > 65535 {
                return Err(format!("invalid dial target {host}:{port}"));
            }
            Ok((host, port))
        }
        serde_json::Value::String(s) => {
            let n = s.trim().trim_start_matches("tcp://").trim_start_matches("udp://").to_string();
            let parsed = parseTargetAddr(serde_json::json!(n.clone()));
            if parsed.get("error").is_some() || parsed.get("host").is_none() {
                return Err(format!("addr must be host:port, got {n:?}"));
            }
            let host = jstr(&parsed, "host");
            let port = ji64(&parsed, "port");
            if host.is_empty() || port <= 0 || port > 65535 {
                return Err(format!("addr must be host:port, got {n:?}"));
            }
            Ok((host, port))
        }
        other => Err(format!("unsupported dial network value: {other}")),
    }
}

/// Loopback targets (localhost / 127.0.0.0-8 / ::1) dial without a scope
/// grant: the Go base dialer allowed loopback for the UI/API health path and
/// the tests exercise it. Everything else must be covered by the gate.
fn isLoopbackHost(host: &str) -> bool {
    let h = host.trim().trim_start_matches(char::from(91)).trim_end_matches(char::from(93)).to_lowercase();
    if h == "localhost" || h.ends_with(".localhost") { return true; }
    h.parse::<std::net::IpAddr>().map(|ip| ip.is_loopback()).unwrap_or(false)
}

/// Pre-dial gate, mirroring target_gate.rs's decision order (pin > grant >
/// exemption) against the engine_state registries. A stateful-guard lease
/// check (stateful_guard.rs) would slot in right here as well - Go consulted
/// it for mutating dials before opening the socket.
fn dialGateAllows(host: &str) -> serde_json::Value {
    if isLoopbackHost(host) { return serde_json::json!({"allow": true, "via": "loopback"}); }
    let h = host.to_lowercase();
    let pins = crate::target_gate::targetCheck::activePins(h.clone(), serde_json::Value::Null);
    if pins.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
        return serde_json::json!({"allow": true, "via": "pin"});
    }
    let grants = grants_lock().clone();
    if crate::target_gate::scopeGrantCover(grants, serde_json::json!({"host": h})).as_bool().unwrap_or(false) {
        return serde_json::json!({"allow": true, "via": "grant"});
    }
    if crate::target_gate::exemptionHolds(serde_json::json!({"host": h})).as_bool().unwrap_or(false) {
        return serde_json::json!({"allow": true, "via": "exemption"});
    }
    serde_json::json!({"allow": false, "via": "uncovered"})
}

fn ctxCancelReason(_ctx: &crate::Ctx) -> &'static str {
    if _ctx.remaining().map(|r| r.is_zero()).unwrap_or(false) { "context deadline exceeded" } else { "context canceled" }
}

/// The bounded dial: parse the target, honour the Ctx, run the pre-dial
/// gate, resolve, then connect each address with a per-addr budget derived
/// from the Ctx deadline (capped at maxDialBudgetMs). Returns the dial JSON
/// contract: success {"dialer":"ok","addr":"ip:port","ms":N,...}; network
/// failure {"dialer":"error","reason":...,"blocked":false}; gate block
/// {"dialer":"error","reason":...,"blocked":true}.
pub fn dialTarget(_ctx: &crate::Ctx, _network: serde_json::Value) -> serde_json::Value {
    let started = std::time::Instant::now();
    let (host, port) = match dialHostPort(&_network) {
        Ok(hp) => hp,
        Err(e) => {
            let r = serde_json::json!({"dialer": "error", "reason": e, "blocked": false,
                "ms": started.elapsed().as_millis() as i64});
            trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
            return r;
        }
    };
    if _ctx.is_cancelled() {
        let r = serde_json::json!({"dialer": "error", "reason": ctxCancelReason(_ctx), "blocked": false,
            "host": host, "port": port, "ms": started.elapsed().as_millis() as i64});
        trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
        return r;
    }
    let gate = dialGateAllows(&host);
    if !gate.get("allow").and_then(|b| b.as_bool()).unwrap_or(false) {
        let r = serde_json::json!({"dialer": "error", "reason": "target not covered by scope", "blocked": true,
            "host": host, "port": port, "gate_via": jstr(&gate, "via"), "ms": started.elapsed().as_millis() as i64});
        trace_push(serde_json::json!({"dial_gate": r, "at": now_iso()}));
        return r;
    }
    // Resolve with the std resolver (blocking); re-check the Ctx afterwards.
    let addrs: Vec<std::net::SocketAddr> = match format!("{host}:{port}").to_socket_addrs() {
        Ok(iter) => {
            let mut v: Vec<std::net::SocketAddr> = iter.collect();
            v.sort();
            v.dedup();
            v
        }
        Err(e) => {
            let r = serde_json::json!({"dialer": "error", "reason": format!("resolve {host}:{port}: {e}"),
                "blocked": false, "host": host, "port": port, "ms": started.elapsed().as_millis() as i64});
            trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
            return r;
        }
    };
    if _ctx.is_cancelled() {
        let r = serde_json::json!({"dialer": "error", "reason": ctxCancelReason(_ctx), "blocked": false,
            "host": host, "port": port, "tried": 0, "ms": started.elapsed().as_millis() as i64});
        trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
        return r;
    }
    dialAddrs(_ctx, host, port, addrs)
}

/// Connect each resolved address under the shared budget. Per-addr budget =
/// the remaining Ctx deadline (or maxDialBudgetMs with no deadline), capped.
pub fn dialAddrs(_ctx: &crate::Ctx, _host: String, _port: i64, _addrs: Vec<std::net::SocketAddr>) -> serde_json::Value {
    let started = std::time::Instant::now();
    let ms = |s: std::time::Instant| s.elapsed().as_millis() as i64;
    let mut last_err = String::new();
    let mut tried: i64 = 0;
    for a in _addrs.iter().take(maxDialAddrs) {
        if _ctx.is_cancelled() {
            let r = serde_json::json!({"dialer": "error", "reason": ctxCancelReason(_ctx), "blocked": false,
                "host": _host, "port": _port, "tried": tried, "ms": ms(started)});
            trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
            return r;
        }
        let budget = _ctx.remaining()
            .unwrap_or(std::time::Duration::from_millis(maxDialBudgetMs))
            .min(std::time::Duration::from_millis(maxDialBudgetMs));
        if budget.is_zero() {
            let r = serde_json::json!({"dialer": "error", "reason": "context deadline exceeded", "blocked": false,
                "host": _host, "port": _port, "tried": tried, "ms": ms(started)});
            trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
            return r;
        }
        match std::net::TcpStream::connect_timeout(a, budget) {
            Ok(_stream) => {
                // The Go origin handed established streams to DialSOCKS5 here
                // when a proxy was configured; this port dials direct and the
                // stream is dropped immediately (probe dial).
                let r = serde_json::json!({"dialer": "ok", "addr": a.to_string(), "ms": ms(started),
                    "blocked": false, "host": _host, "port": _port, "tried": tried + 1, "at": now_iso()});
                trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
                return r;
            }
            Err(e) => {
                last_err = e.to_string();
                tried += 1;
            }
        }
    }
    let r = serde_json::json!({"dialer": "error",
        "reason": if last_err.is_empty() { format!("no addresses to dial for {_host}:{_port}") } else { last_err },
        "blocked": false, "host": _host, "port": _port, "tried": tried, "ms": ms(started)});
    trace_push(serde_json::json!({"dial": r, "at": now_iso()}));
    r
}


// var baseDial = - package-level var, see Go source
// var last error - package-level var, see Go source
// var de *dialError - package-level var, see Go source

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


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_listener_dials_ok() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral loopback port");
        let port = listener.local_addr().expect("local addr").port();
        let r = dialTarget(&crate::Ctx::new(), serde_json::json!(format!("127.0.0.1:{port}")));
        assert_eq!(jstr(&r, "dialer"), "ok", "result: {r}");
        let addr = jstr(&r, "addr");
        assert!(addr.starts_with("127.0.0.1:") && addr.ends_with(&port.to_string()), "addr: {addr}");
        assert!(ji64(&r, "ms") >= 0, "ms must be present: {r}");
        assert_eq!(r.get("blocked").and_then(|b| b.as_bool()), Some(false));
        drop(listener);
    }

    #[test]
    fn closed_port_dials_error() {
        // Bind a listener, learn the port, drop the listener, then dial: the
        // connect is refused with no listener racing the port in-process.
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind an ephemeral loopback port");
        let port = listener.local_addr().expect("local addr").port();
        drop(listener);
        let r = dialTarget(&crate::Ctx::new(), serde_json::json!(format!("127.0.0.1:{port}")));
        assert_eq!(jstr(&r, "dialer"), "error", "result: {r}");
        assert!(!jstr(&r, "reason").is_empty(), "a reason must accompany the error: {r}");
        assert_eq!(r.get("blocked").and_then(|b| b.as_bool()), Some(false),
            "a refused connect is a network failure, not a gate block: {r}");
    }

    #[test]
    fn expired_ctx_short_circuits_the_dial() {
        // A deadline that has already passed short-circuits before resolve.
        let ctx = crate::Ctx::with_timeout(0);
        let r = dialTarget(&ctx, serde_json::json!("127.0.0.1:1"));
        assert_eq!(jstr(&r, "dialer"), "error", "result: {r}");
        assert_eq!(jstr(&r, "reason"), "context deadline exceeded", "result: {r}");
        assert_eq!(r.get("blocked").and_then(|b| b.as_bool()), Some(false));
        // An explicit cancel reports "context canceled".
        let ctx2 = crate::Ctx::new();
        ctx2.cancel();
        let r2 = dialTarget(&ctx2, serde_json::json!("127.0.0.1:1"));
        assert_eq!(jstr(&r2, "reason"), "context canceled", "result: {r2}");
    }

    #[test]
    fn gate_blocks_uncovered_targets() {
        // Non-loopback host with empty pins/grants/exemptions registries: the
        // pre-dial gate refuses it and no socket is opened. Gate decisions
        // drive "blocked": true; only the network dial reports false.
        let r = dialTarget(&crate::Ctx::new(), serde_json::json!("203.0.113.5:80"));
        assert_eq!(jstr(&r, "dialer"), "error", "result: {r}");
        assert!(jstr(&r, "reason").contains("not covered"), "result: {r}");
        assert_eq!(r.get("blocked").and_then(|b| b.as_bool()), Some(true), "result: {r}");
    }
}
