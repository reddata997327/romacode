use crate::kube::{appendEgressLog, canonCIDR, neverListFree, nowIso, policyLock, setEgressLogPath, setPolicy};
// Ported from `sandbox/policy.go` (453 Go LOC).
// Std/external deps: context, json, errors, fmt, io, net, netip, url
// STATUS: partial implementation - core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct EgressLogEntry {
    pub TaskID: String,
    pub TS: String,
    pub Host: String,
    pub Port: i64,
    pub ResolvedIP: String,
    pub Protocol: String,
    pub Decision: String,
    pub Bytes: i64,
}

#[derive(Debug, Clone, Default)]
pub struct EgressLogger {
    pub mu: serde_json::Value,
    pub stdout: serde_json::Value,
    pub file: Option<Box<serde_json::Value>>,
    pub taskID: String,
}

#[derive(Debug, Clone, Default)]
pub struct EgressPolicy {
    pub TaskID: String,
    pub Domains: Vec<String>,
    pub CIDRs: Vec<serde_json::Value>,
    pub Resolver: Option<serde_json::Value>, // func-typed (Go: func(ctx context.Context, host string) ([]netip.Addr, error))
    pub Dialer: Option<serde_json::Value>, // func-typed (Go: func(ctx context.Context, network, addr string) (net.Conn, e)
    pub Logger: Option<Box<serde_json::Value>>,
    pub Never: Vec<serde_json::Value>,
    pub domainSet: serde_json::Value,
    pub domainSetLen: i64,
}

#[derive(Debug, Clone, Default)]
pub struct resolverCtxKey {
    pub func: Option<serde_json::Value>, // func-typed (Go: WithResolver(ctx context.Context, fn func(ctx context.Contex)
    pub r#return: serde_json::Value,
}

impl EgressLogger {
    pub fn Close() -> serde_json::Value {
        ok_obj()
    }
    pub fn Log(_e: serde_json::Value) -> serde_json::Value {
        appendEgressLog(_e.clone());
        serde_json::json!({"logged": true})
    }
}

impl EgressPolicy {
    pub fn domainAllowed(_host: String) -> serde_json::Value {
        let h = _host.trim().trim_end_matches(char::from(46)).to_lowercase();
        let allowed = policyLock().allowed_domains.clone();
        serde_json::json!(allowed.iter().any(|d| h == *d || h.ends_with(&format!(".{d}"))))
    }
    pub fn inNever(_addr: serde_json::Value) -> serde_json::Value {
        let a = _addr.as_str().unwrap_or("");
        let never = policyLock().never_cidrs.clone();
        serde_json::json!(never.iter().any(|c| ip_in_cidr(a, c)))
    }
    pub fn ipInScopeCIDR(_addr: serde_json::Value) -> serde_json::Value {
        let a = _addr.as_str().unwrap_or("");
        let scope = policyLock().scope_cidrs.clone();
        serde_json::json!(scope.iter().any(|c| ip_in_cidr(a, c)))
    }
    pub fn resolve(_ctx: &crate::Ctx, _host: serde_json::Value) -> serde_json::Value {
        use std::net::ToSocketAddrs;
        let _ = _ctx;
        let h = _host.as_str().unwrap_or("").to_string();
        match format!("{h}:0").to_socket_addrs() {
            Ok(addrs) => serde_json::json!({"ips": addrs.map(|a| a.ip().to_string()).collect::<Vec<_>>()}),
            Err(e) => err_obj(e),
        }
    }
    pub fn ResolveAndCheck(_ctx: &crate::Ctx, _host: serde_json::Value) -> serde_json::Value {
        let h = _host.as_str().unwrap_or("").to_string();
        if !Self::domainAllowed(h.clone()).as_bool().unwrap_or(false) {
            return err_obj(format!("domain not in scope: {h}"));
        }
        let r = Self::resolve(_ctx, _host.clone());
        let ips = jarr(&r, "ips");
        for ip in &ips {
            let ipstr = ip.as_str().unwrap_or("").to_string();
            if Self::inNever(serde_json::json!(ipstr.clone())).as_bool().unwrap_or(false) {
                return err_obj(format!("resolved internal address {ipstr}"));
            }
        }
        r
    }
    pub fn DialPinned(_ctx: &crate::Ctx, _host: String, _port: i64, _ip: String) -> serde_json::Value {
        let _ = _ctx;
        match std::net::TcpStream::connect((_ip.as_str(), _port as u16)) {
            Ok(_) => { Self::logDecision(_host, _port, _ip, "tcp".to_string(), 1); ok_obj() }
            Err(e) => err_obj(e),
        }
    }
    pub fn logDecision(_host: String, _port: i64, _ip: String, _protocol: String, _n: i64) -> serde_json::Value {
        appendEgressLog(serde_json::json!({"host": _host, "port": _port, "ip": _ip, "proto": _protocol, "count": _n, "at": nowIso()}));
        ok_obj()
    }
    pub fn CheckURL(_ctx: &crate::Ctx, _rawURL: String) -> serde_json::Value {
        let u = _rawURL.trim().to_string();
        let host_part = u.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("").to_string();
        let host = host_part.rsplit_once(char::from(58)).map(|(h, p)| if p.chars().all(|c| c.is_ascii_digit()) { h.to_string() } else { host_part.clone() }).unwrap_or(host_part);
        Self::ResolveAndCheck(_ctx, serde_json::json!(host))
    }
}

    pub fn mustParsePrefixes(_raw: Vec<String>) -> Vec<serde_json::Value> {
        let mut out = vec![];
        for r in _raw {
            let c = canonCIDR(r.clone());
            if !c.is_empty() { out.push(serde_json::json!(c)); }
        }
        out
    }

    pub fn NewEgressLogger(_taskID: String, _stdout: serde_json::Value) -> serde_json::Value {
        setEgressLogPath(format!("/tmp/roma-egress/{_taskID}.jsonl"));
        serde_json::json!({"taskID": _taskID, "stdout": _stdout})
    }

    pub fn NewEgressPolicy(_taskID: String, _domains: Vec<String>, _cidrs: serde_json::Value) -> serde_json::Value {
        let cidrs: Vec<String> = jarr(&_cidrs, "cidrs").iter()
            .filter_map(|c| c.as_str().map(|s| s.to_string())).collect();
        setPolicy(_domains.clone(), neverListFree(), cidrs.clone());
        serde_json::json!({"taskID": _taskID, "domains": _domains, "cidrs": cidrs})
    }

    pub fn ParseCSV(_raw: String) -> Vec<serde_json::Value> {
        _raw.split(char::from(44)).map(|s| serde_json::json!(s.trim().to_string())).filter(|v| !v.as_str().unwrap_or("").is_empty()).collect::<Vec<_>>()
    }

    pub fn toLowerFast(_s: String) -> serde_json::Value {
        serde_json::json!(_s.chars().map(|c| c.to_ascii_lowercase()).collect::<String>())
    }

    pub fn isDefaultDeniedAddr(_addr: serde_json::Value) -> serde_json::Value {
        EgressPolicy::inNever(_addr)
    }

pub const egressScopeHint: &str = " (approve target in Task Scope; target-gate approval only clears the tool gate and does not widen worker egress)";
// var defaultDeniedPrefixes = - package-level var, see Go source
// var out []string - package-level var, see Go source
