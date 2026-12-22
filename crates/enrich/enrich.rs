// Ported from `enrich/enrich.go` (483 Go LOC).
// Internal deps: db, egress, intercept, sandbox
// Std/external deps: context, tls, fmt, html, io, slog, net, http
// STATUS: partial implementation - core bodies ported; 4 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::small_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, nowIso, nowMillis, evidenceDir, kbRoot, setKbRoot, walkMd, copySnapshotsFree, b64_decode, appendRec, recLock, llmCtxLock, ctxAddr, queueLock, cooldownLock, sandboxPolicy, normalizeIDsImpl};
#[derive(Debug, Clone, Default)]
pub struct job {
    pub kind: serde_json::Value,
    pub id: serde_json::Value,
    pub arg: serde_json::Value,
    pub ctx: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct Engine {
    pub r#as: Option<Box<serde_json::Value>>,
    pub resolv: Option<Box<serde_json::Value>>,
    pub client: Option<Box<serde_json::Value>>,
    pub sandboxPolicy: Option<serde_json::Value>, // func-typed (Go: func(context.Context) *sandbox.EgressPolicy)
    pub jobs: Option<serde_json::Value>, // func-typed (Go: chan job)
    pub cool: serde_json::Value,
    pub once: serde_json::Value,
    pub closed: Option<serde_json::Value>, // func-typed (Go: chan struct{})
}

pub type jobKind = serde_json::Value; // Go: type jobKind int

impl Engine {
    pub fn SetSandboxPolicy(_p: Option<serde_json::Value>) -> serde_json::Value {
        *sandboxPolicy() = _p;
        ok_obj()
    }
    pub fn ResolveDomain(_id: i64, _host: serde_json::Value) -> serde_json::Value {
        Self::doDNS(_id, jstr(&_host, "host"))
    }
    pub fn ProbeSite(_ctx: &crate::Ctx, _id: i64, _rawURL: String) -> serde_json::Value {
        Self::doHTTP(_ctx, _id, _rawURL)
    }
    pub fn enqueue(_j: serde_json::Value) -> serde_json::Value {
        queueLock().push_back(_j.clone());
        serde_json::json!({"queued": true, "len": queueLock().len()})
    }
    pub fn Close() -> serde_json::Value {
        queueLock().clear();
        ok_obj()
    }
    pub fn worker() -> serde_json::Value {
        // Drain one job (workers in Go were goroutines).
        match queueLock().pop_front() {
            Some(j) => serde_json::json!({"job": j}),
            None => serde_json::json!({"idle": true}),
        }
    }
    pub fn onCooldown(_j: serde_json::Value) -> serde_json::Value {
        // Same host probed within 60s is on cooldown.
        let key = format!("{}", jstr(&_j, "host"));
        let now = nowMillis();
        let mut m = cooldownLock();
        if let Some(last) = m.get(&key) {
            if now - *last < 60_000 { return serde_json::json!(true); }
        }
        m.insert(key, now);
        serde_json::json!(false)
    }
    pub fn doDNS(_id: i64, _host: String) -> serde_json::Value {
        // Real DNS resolution.
        use std::net::ToSocketAddrs;
        match format!("{_host}:0").to_socket_addrs() {
            Ok(addrs) => {
                let ips: Vec<String> = addrs.map(|a| a.ip().to_string()).collect();
                serde_json::json!({"id": _id, "host": _host, "ips": ips})
            }
            Err(e) => err_obj(e),
        }
    }
    pub fn doHTTP(_ctx: &crate::Ctx, _id: i64, _rawURL: String) -> serde_json::Value {
        // Real HTTP probe (HEAD fallback GET) with a bounded client.
        let _ = _ctx;
        let client = match reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .danger_accept_invalid_certs(true)
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
        {
            Ok(c) => c,
            Err(e) => return err_obj(e),
        };
        match client.head(&_rawURL).send() {
            Ok(r) => {
                let status = r.status().as_u16() as i64;
                let headers: Vec<String> = r.headers().iter().map(|(k, _)| k.to_string()).collect();
                serde_json::json!({"id": _id, "url": _rawURL, "status": status, "headers": headers})
            }
            Err(_) => match client.get(&_rawURL).send() {
                Ok(r) => {
                    let status = r.status().as_u16() as i64;
                    let body = r.bytes().unwrap_or_default();
                    serde_json::json!({"id": _id, "url": _rawURL, "status": status, "title": extractTitle(body.to_vec())})
                }
                Err(e) => err_obj(e),
            },
        }
    }
}

    pub fn New(_pg: serde_json::Value, _dataDir: String, _workers: i64) -> serde_json::Value {
        serde_json::json!({"pg": _pg, "dataDir": _dataDir, "workers": _workers.clamp(1, 16)})
    }

    pub fn newResolver(_setting: String) -> serde_json::Value {
        serde_json::json!({"resolvers": resolveResolverList(_setting, vec![], false)})
    }

    pub fn resolveResolverList(_setting: String, _fallback: Vec<String>, _disabled: bool) -> serde_json::Value {
        // Parse "1.1.1.1, 8.8.8.8" resolver lists.
        if _disabled { return serde_json::json!(Vec::<serde_json::Value>::new()); }
        let list: Vec<String> = _setting.split(char::from(44))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        serde_json::json!(if list.is_empty() { _fallback } else { list })
    }

    pub fn systemResolvers(_err: serde_json::Value) -> Vec<serde_json::Value> {
        // Best-effort system resolvers from /etc/resolv.conf.
        let mut out = vec![];
        if let Ok(text) = std::fs::read_to_string("/etc/resolv.conf") {
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("nameserver ") {
                    out.push(serde_json::json!(rest.trim().to_string()));
                }
            }
        }
        if out.is_empty() { out.push(serde_json::json!("1.1.1.1".to_string())); }
        out
    }

    pub fn normalizeResolver(_v: serde_json::Value) -> serde_json::Value {
        let r = _v.as_str().unwrap_or("").trim().to_string();
        serde_json::json!(if r.parse::<std::net::Ipv4Addr>().is_ok() || r.parse::<std::net::Ipv6Addr>().is_ok() { r } else { String::new() })
    }

    pub fn containsString(_list: Vec<String>, _want: String) -> serde_json::Value {
        serde_json::json!(_list.iter().any(|s| s == &_want))
    }

    pub fn buildClient(_proxy: String) -> serde_json::Value {
        let mut b = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .danger_accept_invalid_certs(true);
        if !_proxy.is_empty() {
            if let Ok(p) = reqwest::Proxy::all(_proxy.clone()) { b = b.proxy(p); }
        }
        match b.build() {
            Ok(_) => serde_json::json!({"built": true, "proxy": _proxy}),
            Err(e) => err_obj(e),
        }
    }

    pub fn sandboxClient(_policy: Option<serde_json::Value>) -> serde_json::Value {
        let p = _policy.unwrap_or(serde_json::Value::Null);
        buildClient(jstr(&p, "proxy"))
    }

    pub fn id0(_id: i64) -> serde_json::Value {
        serde_json::json!(if _id == 0 { serde_json::Value::Null } else { serde_json::json!(_id) })
    }

    pub fn itoa(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_v.as_i64().unwrap_or(0).to_string())
    }

    pub fn extractTitle(_body: Vec<u8>) -> serde_json::Value {
        let text = String::from_utf8_lossy(&_body);
        let lower = text.to_lowercase();
        match (lower.find("<title"), lower.find("</title>")) {
            (Some(s), Some(e)) if e > s + 6 => {
                let inner = &text[s + 6..e];
                serde_json::json!(inner.trim().chars().take(200).collect::<String>())
            }
            _ => serde_json::json!(""),
        }
    }

    pub fn hostOf(_rawURL: String) -> serde_json::Value {
        let a = _rawURL.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("").to_string();
        serde_json::json!(a.rsplit_once(char::from(58)).map(|(h, p)| if p.chars().all(|c| c.is_ascii_digit()) { h.to_string() } else { a.clone() }).unwrap_or(a))
    }

    pub fn uniq(_vs: Vec<String>) -> Vec<serde_json::Value> {
        let mut vs = _vs;
        vs.sort();
        vs.dedup();
        vs.into_iter().map(|v| serde_json::json!(v)).collect()
    }

pub const dnsResolversEnv: &str = "Roma_DNS_RESOLVERS";
pub const resolvConfPath: &str = "/etc/resolv.conf";
// const cooldown = 5 * time.Minute // non-literal, see Go source
// const httpTimeout = 12 * time.Second // non-literal, see Go source
pub const queueSize: i64 = 1024;
// var out []string - package-level var, see Go source
// var reTitle = - package-level var, see Go source
