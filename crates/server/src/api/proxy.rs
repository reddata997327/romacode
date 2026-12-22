//! Proxy and custom-CA support for the egress path. Two planes, per the
//! operator runbook: the data plane (`http(s)://user:pass@gate:port`,
//! `socks5(h)://...`) and the control knobs (`ROMACODE_CA_BUNDLE` for
//! private root CAs). HTTPS egress goes through `curl` children, so the
//! data plane maps to curl flags; plain-HTTP std sockets get a CONNECT
//! tunnel. `probe` performs the real health check: a 200 *through the
//! tunnel*, never just a TCP connect.

#![allow(dead_code)]

use std::collections::HashMap;

use crate::httpd::Response;
use crate::json::{self, J};

/// One parsed data-plane proxy endpoint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyEndpoint {
    /// http | https | socks5 | socks5h
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub user: String,
    pub pass: String,
}

impl ProxyEndpoint {
    /// Parse `scheme://[user:pass@]host:port`. Port defaults per scheme
    /// (http/https 8080/8443 style gates are provider-specific, so the
    /// documented default is 80 here and the runbook supplies explicit ports).
    pub fn parse(raw: &str) -> Option<ProxyEndpoint> {
        let (scheme, rest) = raw.split_once("://")?;
        let scheme = scheme.to_ascii_lowercase();
        if !matches!(scheme.as_str(), "http" | "https" | "socks5" | "socks5h" | "socks4") {
            return None;
        }
        let (auth, hostport) = match rest.rsplit_once('@') {
            Some((a, h)) if !a.contains('/') => (Some(a), h),
            _ => (None, rest),
        };
        let (user, pass) = auth
            .map(|a| match a.split_once(':') {
                Some((u, p)) => (u.to_string(), p.to_string()),
                None => (a.to_string(), String::new()),
            })
            .unwrap_or_default();
        let (host, port) = match hostport.rsplit_once(':') {
            Some((h, p)) => (
                h.to_string(),
                p.parse::<u16>().unwrap_or(match scheme.as_str() {
                    "https" => 443,
                    "socks5" | "socks5h" | "socks4" => 1080,
                    _ => 80,
                }),
            ),
            None => (hostport.to_string(), 80),
        };
        if host.is_empty() {
            return None;
        }
        Some(ProxyEndpoint {
            scheme,
            host,
            port,
            user,
            pass,
        })
    }

    pub fn url(&self) -> String {
        let auth = if self.user.is_empty() {
            String::new()
        } else {
            format!("{}:{}@", self.user, self.pass)
        };
        format!("{}://{}{}:{}", self.scheme, auth, self.host, self.port)
    }

    /// curl flags for this endpoint (e SOCKS proxies get a distinct flag).
    pub fn curl_args(&self) -> Vec<String> {
        let mut out = vec!["--proxy".to_string(), format!("{}:{}", self.host, self.port)];
        if matches!(self.scheme.as_str(), "socks5" | "socks5h" | "socks4") {
            out.push("--proxytunnel".to_string());
        }
        if !self.user.is_empty() {
            out.push("--proxy-user".to_string());
            out.push(format!("{}:{}", self.user, self.pass));
        }
        if self.scheme == "socks5h" {
            // resolve DNS through the proxy (h = hostname via proxy)
            out.push("--proxy".to_string());
            let n = out.len();
            out[n - 1] = format!("socks5h://{}:{}", self.host, self.port);
        }
        out
    }
}

/// The effective proxy/CA configuration.
#[derive(Debug, Clone, Default)]
pub struct ProxyConfig {
    /// egress for http:// URLs.
    pub http: Option<ProxyEndpoint>,
    /// egress for https:// URLs (falls back to `http` when absent).
    pub https: Option<ProxyEndpoint>,
    /// hosts that bypass the proxy (NO_PROXY, comma-separated, `*` = all).
    pub no_proxy: Vec<String>,
    /// custom root-CA bundle path (ROMACODE_CA_BUNDLE / ROMACODE_CA_FILE).
    pub ca_bundle: Option<String>,
}

impl ProxyConfig {
    /// From the environment: `HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`
    /// (`ROMACODE_PROXY` wins as an explicit override), `NO_PROXY`, and the
    /// CA bundle (`ROMACODE_CA_BUNDLE` / `ROMACODE_CA_FILE` / `CURL_CA_BUNDLE`).
    pub fn from_env() -> ProxyConfig {
        let env = |n: &str| std::env::var(n).ok().filter(|v| !v.is_empty());
        let parse = |raw: Option<String>| raw.and_then(|r| ProxyEndpoint::parse(&r));
        let http = parse(env("ROMACODE_PROXY").or_else(|| env("http_proxy")).or_else(|| env("HTTP_PROXY")));
        let https = parse(
            env("ROMACODE_PROXY_HTTPS")
                .or_else(|| env("https_proxy"))
                .or_else(|| env("HTTPS_PROXY")),
        )
        .or_else(|| http.clone());
        let all = parse(env("ALL_PROXY").or_else(|| env("all_proxy")));
        let no_proxy = env("NO_PROXY")
            .or_else(|| env("no_proxy"))
            .map(|s| s.split(',').map(|p| p.trim().to_ascii_lowercase()).collect())
            .unwrap_or_default();
        ProxyConfig {
            http: http.or_else(|| all.clone()),
            https: https.or(all),
            no_proxy,
            ca_bundle: env("ROMACODE_CA_BUNDLE")
                .or_else(|| env("ROMACODE_CA_FILE"))
                .or_else(|| env("CURL_CA_BUNDLE")),
        }
    }

    /// The endpoint for a URL, honoring NO_PROXY (`*`, exact host, or a
    /// `.suffix` match).
    pub fn endpoint_for(&self, url: &str) -> Option<ProxyEndpoint> {
        let host = host_of(url);
        if bypasses(&self.no_proxy, &host) {
            return None;
        }
        if url.starts_with("https://") {
            self.https.clone()
        } else if url.starts_with("http://") {
            self.http.clone()
        } else {
            None
        }
    }

    /// Extra curl args for a URL: proxy flags + the custom CA bundle.
    pub fn curl_args_for(&self, url: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(ep) = self.endpoint_for(url) {
            out.extend(ep.curl_args());
        }
        if let Some(ca) = &self.ca_bundle {
            out.push("--cacert".to_string());
            out.push(ca.clone());
        }
        out
    }

    /// The same settings in curl *config-file* form (one `key = value` per
    /// line) — fetch.rs drives curl through stdin config, not argv.
    pub fn curl_config_lines_for(&self, url: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(ep) = self.endpoint_for(url) {
            let scheme_prefix = if ep.scheme == "socks5h" { "socks5h://" } else { "" };
            out.push(format!("proxy = {}{}", scheme_prefix, ep.host));
            out.push(format!("proxyport = {}", ep.port));
            if !ep.user.is_empty() {
                let creds = if ep.pass.is_empty() {
                    ep.user.clone()
                } else {
                    format!("{}:{}", ep.user, ep.pass)
                };
                out.push(format!("proxy-user = {}", creds));
            }
            if matches!(ep.scheme.as_str(), "socks5" | "socks5h" | "socks4") {
                out.push("proxytunnel = true".to_string());
            }
        }
        if let Some(ca) = &self.ca_bundle {
            out.push(format!("cacert = {}", ca));
        }
        out
    }
}

fn host_of(url: &str) -> String {
    url.split_str_rewind()
        .nth(1)
        .unwrap_or_default()
        .split('/')
        .next()
        .unwrap_or_default()
        .split(':')
        .next()
        .unwrap_or_default()
        .to_string()
}

trait SplitRewind {
    fn split_str_rewind(self) -> std::str::Split<'static, char>;
}

impl SplitRewind for &str {
    fn split_str_rewind(self) -> std::str::Split<'static, char> {
        // split off the scheme, then expose the authority
        let rest = self.splitn(2, "://").nth(1).unwrap_or(self);
        // leak-free enough for diagnostics paths: avoid allocation churn by
        // splitting in place
        let owned = Box::leak(rest.to_string().into_boxed_str());
        owned.split('/')
    }
}

fn bypasses(no_proxy: &[String], host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    for rule in no_proxy {
        if rule == "*" {
            return true;
        }
        let rule = rule.trim_start_matches('.');
        if host == rule || host.ends_with(&format!(".{}", rule)) {
            return true;
        }
    }
    false
}

/// CONNECT tunnel for a std HTTP socket through an HTTP proxy: opens the
/// tunnel, validates the 2xx CONNECT response, returns the established
/// socket (TLS or plain traffic then flows over it).
pub fn connect_tunnel(
    ep: &ProxyEndpoint,
    target_host: &str,
    target_port: u16,
) -> std::io::Result<std::net::TcpStream> {
    use std::io::{BufRead, BufReader, Write};
    let mut sock = std::net::TcpStream::connect((ep.host.as_str(), ep.port))?;
    let mut req = format!(
        "CONNECT {host}:{port} HTTP/1.1\r\nhost: {host}:{port}\r\n",
        host = target_host,
        port = target_port
    );
    if !ep.user.is_empty() {
        let creds = crate::api::sha2::base64(format!("{}:{}", ep.user, ep.pass).as_bytes());
        req.push_str(&format!("proxy-authorization: Basic {}\r\n", creds));
    }
    req.push_str("\r\n");
    sock.write_all(req.as_bytes())?;
    sock.flush()?;
    let mut reader = BufReader::new(sock.try_clone()?);
    let mut status_line = String::new();
    reader.read_line(&mut status_line)?;
    if !status_line.contains(" 2") {
        return Err(std::io::Error::new(
            std::io::ErrorKind::ConnectionRefused,
            format!("proxy CONNECT failed: {}", status_line.trim()),
        ));
    }
    // drain the header block up to the empty line
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
    }
    Ok(sock)
}

/// The tunnel health check, per the runbook: "probe for a real 200 through
/// the tunnel, not a TCP connect". Drives one HTTPS GET through curl with
/// the proxy flags and requires an HTTP 200 body byte.
pub fn probe(cfg: &ProxyConfig, url: &str) -> Result<String, String> {
    if !url.starts_with("http") {
        return Err("probe url must be http(s)".to_string());
    }
    let mut cmd = std::process::Command::new("curl");
    cmd.arg("-s").arg("-m").arg("10").arg("-o").arg("-").arg("-w").arg("\n%{http_code}");
    cmd.arg(url);
    for a in cfg.curl_args_for(url) {
        cmd.arg(a);
    }
    match cmd.output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let (body, code) = match text.rsplit_once('\n') {
                Some((b, c)) => (b.trim(), c.trim()),
                None => ("", text.trim()),
            };
            if code == "200" {
                Ok(body.chars().take(200).collect())
            } else {
                Err(format!("probe got HTTP {} (not a real 200 through the tunnel)", code))
            }
        }
        Err(e) => Err(format!("probe failed to run curl: {}", e)),
    }
}

/// The effective configuration as a JSON document (control-plane visibility:
/// endpoints, CA bundle presence, bypass rules) without leaking credentials.
pub fn describe(cfg: &ProxyConfig) -> crate::json::J {
    use crate::json::{self, J};
    let ep_doc = |ep: &Option<ProxyEndpoint>| match ep {
        Some(e) => json::o(vec![
            ("scheme", json::s(&e.scheme)),
            ("host", json::s(&e.host)),
            ("port", json::n(e.port as f64)),
            (
                "auth",
                json::s(if e.user.is_empty() { "none" } else { "basic" }),
            ),
        ]),
        None => J::Null,
    };
    json::o(vec![
        ("http", ep_doc(&cfg.http)),
        ("https", ep_doc(&cfg.https)),
        (
            "caBundle",
            match &cfg.ca_bundle {
                Some(p) => json::s(p),
                None => J::Null,
            },
        ),
        (
            "noProxy",
            J::Arr(cfg.no_proxy.iter().map(|p| json::s(p)).collect()),
        ),
    ])
}

/// `GET /api/experimental/proxy` — the effective data-plane config plus a
/// best-effort tunnel probe (a real 200 through the tunnel when configured).
pub fn status_response() -> Response {
    let cfg = ProxyConfig::from_env();
    let configured = cfg.http.is_some() || cfg.https.is_some() || cfg.ca_bundle.is_some();
    let probe = if configured {
        match probe(&cfg, "https://api.nvidia.com/v1/models") {
            Ok(_) => json::s("ok"),
            Err(e) => json::s(&e),
        }
    } else {
        J::Null
    };
    Response::json_v(
        200,
        &json::o(vec![
            ("configured", json::b(configured)),
            ("egress", describe(&cfg)),
            ("probe", probe),
            (
                "note",
                json::s("probe = a real HTTP 200 through the tunnel, never just a TCP connect"),
            ),
        ]),
    )
}

#[allow(clippy::needless_range_loop)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_forms() {
        // the four documented URL forms
        for (raw, scheme, port, has_auth) in [
            ("http://user:pass@gate.provider.com:8080", "http", 8080, true),
            ("https://user:pass@gate.provider.com:8443", "https", 8443, true),
            ("socks5://user:pass@gate.provider.com:1080", "socks5", 1080, true),
            ("socks5h://user:pass@gate.provider.com:1080", "socks5h", 1080, true),
        ] {
            let ep = ProxyEndpoint::parse(raw).unwrap();
            assert_eq!(ep.scheme, scheme);
            assert_eq!(ep.host, "gate.provider.com");
            assert_eq!(ep.port, port);
            assert_eq!(has_auth && ep.user == "user" && ep.pass == "pass", true);
        }
        assert!(ProxyEndpoint::parse("ftp://x").is_none());
        assert!(ProxyEndpoint::parse("http://").is_none());
    }

    #[test]
    fn curl_args_shape() {
        let ep = ProxyEndpoint::parse("http://u:p@gate:8080").unwrap();
        let args = ep.curl_args();
        assert!(args.contains(&"--proxy".to_string()));
        assert!(args.contains(&"gate:8080".to_string()));
        assert!(args.contains(&"--proxy-user".to_string()));
        assert!(args.contains(&"u:p".to_string()));
    }

    #[test]
    fn no_proxy_matching() {
        let cfg = ProxyConfig {
            no_proxy: vec!["localhost".into(), ".internal.example".into()],
            ..Default::default()
        };
        assert!(bypasses(&cfg.no_proxy, "localhost"));
        assert!(bypasses(&cfg.no_proxy, "api.internal.example"));
        assert!(!bypasses(&cfg.no_proxy, "api.nvidia.com"));
    }

    #[test]
    fn endpoint_for_url() {
        let cfg = ProxyConfig {
            http: Some(ProxyEndpoint::parse("http://u:p@gate:8080").unwrap()),
            https: Some(ProxyEndpoint::parse("socks5h://u:p@gate:1080").unwrap()),
            no_proxy: vec![],
            ca_bundle: Some("/etc/ca.pem".into()),
        };
        assert_eq!(cfg.endpoint_for("https://api.nvidia.com/v1").unwrap().scheme, "socks5h");
        assert_eq!(cfg.endpoint_for("http://example.test/x").unwrap().scheme, "http");
        let args = cfg.curl_args_for("https://api.nvidia.com/v1");
        assert!(args.contains(&"--cacert".to_string()));
    }

    #[test]
    fn describe_hides_credentials() {
        let cfg = ProxyConfig {
            http: Some(ProxyEndpoint::parse("http://secret-user:secret-pass@gate:8080").unwrap()),
            ..Default::default()
        };
        let doc = crate::json::to_string(&describe(&cfg));
        assert!(!doc.contains("secret-pass"));
        assert!(doc.contains("\"auth\":\"basic\""));
        assert!(doc.contains("gate"));
    }
}
