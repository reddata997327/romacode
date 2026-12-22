//! Rust counterpart of the TypeScript module `romacode/packages/server/src/fetch.rs`.
//! The outbound HTTP client (`fetchLayer(options.fetch)` / `httpFetch`):
//! a pure-std HTTP/1.1 client used to reach local OpenAI-compatible
//! providers (Ollama :11434, LM Studio :1234, vLLM :8000) and any
//! `ROMACODE_FETCH_URL` configured upstream.

#![allow(dead_code)]

use crate::json::{self, J};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::sync::Mutex;
use std::time::Duration;

pub const DEFAULT_TIMEOUT_SECS: u64 = 300;

#[derive(Debug, Clone)]
pub struct FetchTarget {
    pub host: String,
    pub port: u16,
    pub base_path: String,
}

/// Provider discovery mirrors the original's provider registry: probe the
/// well-known local OpenAI-compatible endpoints, then env overrides.
/// Starts what the first request would start. This fetch layer is std-only (HTTPS goes through `curl`), so there is no
/// runtime or client to bring up; callers that pre-warm before counting threads (the provider tests) still compile.
pub fn warm() {}

pub fn probe_local_targets() -> Vec<FetchTarget> {
    let mut out = Vec::new();
    if let Ok(url) = std::env::var("ROMACODE_PROVIDER_URL") {
        if !url.is_empty() {
            if let Some(t) = parse_url(&url) {
                out.push(t);
            }
        }
    }
    for (host, port, path) in [
        ("127.0.0.1", 11434u16, "/v1"), // Ollama
        ("127.0.0.1", 1234u16, "/v1"),  // LM Studio
        ("127.0.0.1", 8000u16, "/v1"),  // vLLM
    ] {
        if !out.iter().any(|t| t.port == port) {
            out.push(FetchTarget {
                host: host.into(),
                port,
                base_path: path.into(),
            });
        }
    }
    out
}

pub fn parse_url(url: &str) -> Option<FetchTarget> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => {
            (h.to_string(), p.parse().ok()?)
        }
        _ => (hostport.to_string(), 80),
    };
    Some(FetchTarget {
        host,
        port,
        base_path: path.trim_end_matches('/').to_string(),
    })
}

pub struct HttpResponse {
    pub status: u16,
    pub body: String,
}

/// Blocking POST with JSON body (`fetch` parity for the server's own calls).
pub fn post_json(
    target: &FetchTarget,
    path: &str,
    body: &J,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    let payload = json::to_string(body);
    let mut stream = TcpStream::connect((target.host.as_str(), target.port))
        .map_err(|e| format!("connect {}:{}: {}", target.host, target.port, e))?;
    stream.set_read_timeout(Some(timeout)).ok();
    let req = format!(
        "POST {}{} HTTP/1.1\r\nhost: {}:{}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        target.base_path,
        path,
        target.host,
        target.port,
        payload.len(),
        payload
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    read_all(&mut stream)
}

/// Blocking GET.
pub fn get(target: &FetchTarget, path: &str, timeout: Duration) -> Result<HttpResponse, String> {
    let mut stream = TcpStream::connect((target.host.as_str(), target.port))
        .map_err(|e| format!("connect {}:{}: {}", target.host, target.port, e))?;
    stream.set_read_timeout(Some(timeout)).ok();
    let req = format!(
        "GET {}{} HTTP/1.1\r\nhost: {}:{}\r\nconnection: close\r\n\r\n",
        target.base_path, path, target.host, target.port
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    read_all(&mut stream)
}

fn read_all(stream: &mut TcpStream) -> Result<HttpResponse, String> {
    let mut reader = BufReader::new(stream);
    let mut status_line = String::new();
    reader
        .read_line(&mut status_line)
        .map_err(|e| e.to_string())?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);
    let mut content_length: Option<usize> = None;
    let mut chunked = false;
    loop {
        let mut h = String::new();
        if reader.read_line(&mut h).map_err(|e| e.to_string())? == 0 {
            break;
        }
        let h = h.trim_end().to_ascii_lowercase();
        if h.is_empty() {
            break;
        }
        if let Some(v) = h.strip_prefix("content-length:") {
            content_length = v.trim().parse().ok();
        }
        if h.starts_with("transfer-encoding:") && h.contains("chunked") {
            chunked = true;
        }
    }
    let mut body = Vec::new();
    if chunked {
        loop {
            let mut size_line = String::new();
            if reader
                .read_line(&mut size_line)
                .map_err(|e| e.to_string())?
                == 0
            {
                break;
            }
            let size = usize::from_str_radix(size_line.trim(), 16).unwrap_or(0);
            if size == 0 {
                break;
            }
            let mut chunk = vec![0u8; size];
            reader.read_exact(&mut chunk).map_err(|e| e.to_string())?;
            body.extend_from_slice(&chunk);
            let mut crlf = [0u8; 2];
            let _ = reader.read_exact(&mut crlf);
        }
    } else if let Some(len) = content_length {
        let mut buf = vec![0u8; len];
        reader.read_exact(&mut buf).map_err(|e| e.to_string())?;
        body = buf;
    } else {
        reader.read_to_end(&mut body).map_err(|e| e.to_string())?;
    }
    Ok(HttpResponse {
        status,
        body: String::from_utf8_lossy(&body).into_owned(),
    })
}

/// The first model id a target serves (`/v1/models` -> `data[0].id`).
pub fn first_model(target: &FetchTarget) -> Option<String> {
    let resp = get(target, "/models", Duration::from_secs(2)).ok()?;
    let v = json::parse(&resp.body).ok()?;
    let arr = v.get("data").and_then(|d| d.as_arr())?;
    arr.first()
        .and_then(|m| m.get("id"))
        .and_then(|id| id.as_str())
        .map(|s| s.to_string())
}

/// Probe `/models` on a target to decide provider availability.
/// Results are cached for 30 seconds per port so listing endpoints stay fast.
pub fn is_reachable(target: &FetchTarget) -> bool {
    use std::sync::Mutex;
    use std::time::Instant;
    static CACHE: Mutex<Vec<(u16, bool, Instant)>> = Mutex::new(Vec::new());
    {
        let cache = CACHE.lock().unwrap();
        if let Some((_, ok, at)) = cache.iter().find(|(p, _, _)| *p == target.port) {
            if at.elapsed() < std::time::Duration::from_secs(30) {
                return *ok;
            }
        }
    }
    let ok = matches!(
        get(target, "/models", Duration::from_secs(2)),
        Ok(HttpResponse {
            status: 200..=299,
            ..
        })
    );
    let mut cache = CACHE.lock().unwrap();
    cache.retain(|(p, _, _)| *p != target.port);
    cache.push((target.port, ok, Instant::now()));
    ok
}

// ------------------------------------------------------------------------------------------------------------------
// Generic requests with headers, for the hosted providers (see provider.rs).
//
// `http://` goes over the std stream above. `https://` goes through `curl`: this crate is std-only and has no TLS,
// and curl brings the platform's CA roots and proxy settings. The URL, the headers (which hold the API key) and the
// body reach curl on stdin as a config file (`-K -`), so no secret appears in the process list.
// ------------------------------------------------------------------------------------------------------------------

/// `scheme://host[:port]/path?query` split into its parts. The port defaults to 80/443.
pub fn split_url(url: &str) -> Option<(bool, String, u16, String)> {
    let (tls, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else {
        (false, url.strip_prefix("http://")?)
    };
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], rest[i..].to_string()),
        None => (rest, "/".to_string()),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
            (h.to_string(), p.parse().ok()?)
        }
        _ => (hostport.to_string(), if tls { 443 } else { 80 }),
    };
    (!host.is_empty()).then_some((tls, host, port, path))
}

/// One HTTP request. `method` is GET or POST; `body` is sent as `application/json` when present.
pub fn request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    let (tls, host, port, path) =
        split_url(url).ok_or_else(|| format!("not an http(s) URL: {url}"))?;
    if tls {
        return curl(method, url, headers, body, timeout);
    }
    // plain http: through a proxy CONNECT tunnel when one is configured for
    // this host (NO_PROXY honored), else direct
    let proxy_cfg = crate::api::proxy::ProxyConfig::from_env();
    let mut stream = match proxy_cfg.endpoint_for(url) {
        Some(ep) if ep.scheme.starts_with("http") => {
            crate::api::proxy::connect_tunnel(&ep, &host, port)
                .map_err(|e| format!("proxy tunnel: {e}"))?
        }
        Some(_) => {
            // socks endpoints ride curl as well
            return curl(method, url, headers, body, timeout);
        }
        None => TcpStream::connect((host.as_str(), port))
            .map_err(|e| format!("connect {host}:{port}: {e}"))?,
    };
    stream.set_read_timeout(Some(timeout)).ok();
    stream.set_write_timeout(Some(timeout)).ok();
    let mut req = format!("{method} {path} HTTP/1.1\r\nhost: {host}:{port}\r\nconnection: close\r\naccept: application/json\r\n");
    for (name, value) in headers {
        req.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = body {
        req.push_str(&format!(
            "content-type: application/json\r\ncontent-length: {}\r\n",
            body.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(body) = body {
        req.push_str(body);
    }
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    read_all(&mut stream)
}

/// A curl config-file string: inside double quotes `\`, `"` and the control characters are backslash-escaped.
pub fn curl_quote(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// One HTTP request returning raw bytes (binary downloads: images, videos,
/// archives). Same transport rules as `request` — HTTPS through curl, HTTP
/// direct/proxy — but the body is kept byte-exact instead of going through a
/// lossy UTF-8 conversion.
pub fn request_bytes(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    let (tls, host, port, path) =
        split_url(url).ok_or_else(|| format!("not an http(s) URL: {url}"))?;
    if tls {
        return curl_bytes(method, url, headers, body, timeout);
    }
    // plain http: same wire shape as `request`, bytes preserved
    let proxy_cfg = crate::api::proxy::ProxyConfig::from_env();
    let mut stream = match proxy_cfg.endpoint_for(url) {
        Some(ep) if ep.scheme.starts_with("http") => {
            crate::api::proxy::connect_tunnel(&ep, &host, port)
                .map_err(|e| format!("proxy tunnel: {e}"))?
        }
        Some(_) => {
            return curl_bytes(method, url, headers, body, timeout);
        }
        None => TcpStream::connect((host.as_str(), port))
            .map_err(|e| format!("connect {host}:{port}: {e}"))?,
    };
    stream.set_read_timeout(Some(timeout)).ok();
    stream.set_write_timeout(Some(timeout)).ok();
    let mut req = format!("{method} {path} HTTP/1.1\r\nhost: {host}:{port}\r\nconnection: close\r\naccept: application/octet-stream\r\n");
    for (name, value) in headers {
        req.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = body {
        req.push_str(&format!(
            "content-type: application/json\r\ncontent-length: {}\r\n",
            body.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(body) = body {
        req.push_str(body);
    }
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    let bytes = read_all_bytes(&mut stream)?;
    // split the raw response: status line + headers + body
    let split = bytes
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("no http header/body separator")?;
    Ok(bytes[split + 4..].to_vec())
}

fn curl_bytes(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<Vec<u8>, String> {
    use std::process::{Command, Stdio};
    let mut config = format!(
        "url = {}\nrequest = {}\n",
        curl_quote(url),
        curl_quote(method)
    );
    for line in crate::api::proxy::ProxyConfig::from_env().curl_config_lines_for(url) {
        config.push_str(&line);
        config.push('\n');
    }
    config.push_str("header = \"accept: application/octet-stream\"\n");
    for (name, value) in headers {
        config.push_str(&format!(
            "header = {}\n",
            curl_quote(&format!("{name}: {value}"))
        ));
    }
    if let Some(body) = body {
        config.push_str(&format!("data-binary = {}\n", curl_quote(body)));
    }
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--max-time",
        ])
        .arg(timeout.as_secs().max(1).to_string())
        .args(["--write-out", "\n%{http_code}", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                "curl is needed to reach hosted providers over HTTPS, but it is not installed"
                    .to_string()
            }
            _ => format!("cannot start curl: {e}"),
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(if err.is_empty() {
            format!("curl exited with {}", out.status)
        } else {
            err.to_string()
        });
    }
    // the status code rides on the last line (`\n%{http_code}`)
    let pos = out
        .stdout
        .iter()
        .rposition(|&b| b == b'\n')
        .ok_or("curl returned no status")?;
    let status_bytes = &out.stdout[pos + 1..];
    let status = String::from_utf8_lossy(status_bytes)
        .trim()
        .parse::<u16>()
        .map_err(|_| "curl returned an unparsable status".to_string())?;
    if !(200..300).contains(&status) {
        return Err(format!("HTTP {status}"));
    }
    Ok(out.stdout[..pos].to_vec())
}

fn read_all_bytes(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    use std::io::Read as _;
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| format!("read: {e}"))?;
    Ok(buf)
}

fn curl(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<HttpResponse, String> {
    use std::process::{Command, Stdio};
    let mut config = format!(
        "url = {}\nrequest = {}\n",
        curl_quote(url),
        curl_quote(method)
    );
    // proxy / custom-CA (data plane + CA bundle), honored per URL with NO_PROXY
    for line in crate::api::proxy::ProxyConfig::from_env().curl_config_lines_for(url) {
        config.push_str(&line);
        config.push('\n');
    }
    config.push_str("header = \"accept: application/json\"\n");
    for (name, value) in headers {
        config.push_str(&format!(
            "header = {}\n",
            curl_quote(&format!("{name}: {value}"))
        ));
    }
    if let Some(body) = body {
        config.push_str("header = \"content-type: application/json\"\n");
        config.push_str(&format!("data-binary = {}\n", curl_quote(body)));
    }
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--max-time",
        ])
        .arg(timeout.as_secs().max(1).to_string())
        .args(["--write-out", "\n%{http_code}", "--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                "curl is needed to reach hosted providers over HTTPS, but it is not installed"
                    .to_string()
            }
            _ => format!("cannot start curl: {e}"),
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(if err.is_empty() {
            format!("curl exited with {}", out.status)
        } else {
            err.to_string()
        });
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let (body, code) = text.rsplit_once('\n').ok_or("curl returned no status")?;
    let status = code
        .trim()
        .parse::<u16>()
        .map_err(|_| format!("curl returned status {code:?}"))?;
    Ok(HttpResponse {
        status,
        body: body.to_string(),
    })
}

// ---- full-response requests (status + headers + raw body) ------------------
// Used by the browser tunnel's `http` frames, which relay the response
// envelope (status, headers, body) to the attached client, not just the body.

/// One HTTP response with its envelope: status, headers in wire order, and
/// the raw (byte-exact) body.
pub struct FullResponse {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

/// One HTTP request returning the full response envelope. Same transport
/// rules as `request`/`request_bytes` — HTTPS through the curl subprocess
/// (with `--include` so the header block rides along), plain HTTP direct or
/// through a configured proxy CONNECT tunnel — but the status line and the
/// header list are kept next to the body. `content-type` is only defaulted
/// to `application/json` when a body is present and the caller did not
/// supply one (the tunnel relays client-chosen content types).
pub fn request_full(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<FullResponse, String> {
    let (tls, host, port, path) =
        split_url(url).ok_or_else(|| format!("not an http(s) URL: {url}"))?;
    if tls {
        return curl_full(method, url, headers, body, timeout);
    }
    // plain http: direct, or through a proxy CONNECT tunnel when one is
    // configured for this host (NO_PROXY honored); socks endpoints ride curl
    let proxy_cfg = crate::api::proxy::ProxyConfig::from_env();
    let mut stream = match proxy_cfg.endpoint_for(url) {
        Some(ep) if ep.scheme.starts_with("http") => {
            crate::api::proxy::connect_tunnel(&ep, &host, port)
                .map_err(|e| format!("proxy tunnel: {e}"))?
        }
        Some(_) => return curl_full(method, url, headers, body, timeout),
        None => TcpStream::connect((host.as_str(), port))
            .map_err(|e| format!("connect {host}:{port}: {e}"))?,
    };
    stream.set_read_timeout(Some(timeout)).ok();
    stream.set_write_timeout(Some(timeout)).ok();
    let has_content_type = headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
    let mut req = format!("{method} {path} HTTP/1.1\r\nhost: {host}:{port}\r\nconnection: close\r\n");
    for (name, value) in headers {
        req.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = body {
        if !has_content_type {
            req.push_str("content-type: application/json\r\n");
        }
        req.push_str(&format!("content-length: {}\r\n", body.len()));
    }
    req.push_str("\r\n");
    if let Some(body) = body {
        req.push_str(body);
    }
    stream
        .write_all(req.as_bytes())
        .map_err(|e| e.to_string())?;
    read_response_full(&mut stream)
}

fn curl_full(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
) -> Result<FullResponse, String> {
    use std::process::{Command, Stdio};
    let mut config = format!(
        "url = {}\nrequest = {}\n",
        curl_quote(url),
        curl_quote(method)
    );
    for line in crate::api::proxy::ProxyConfig::from_env().curl_config_lines_for(url) {
        config.push_str(&line);
        config.push('\n');
    }
    let has_content_type = headers
        .iter()
        .any(|(name, _)| name.eq_ignore_ascii_case("content-type"));
    for (name, value) in headers {
        config.push_str(&format!(
            "header = {}\n",
            curl_quote(&format!("{name}: {value}"))
        ));
    }
    if let Some(body) = body {
        if !has_content_type {
            config.push_str("header = \"content-type: application/json\"\n");
        }
        config.push_str(&format!("data-binary = {}\n", curl_quote(body)));
    }
    // `--include`: the status line + header block are written into stdout
    // ahead of the (curl-decoded) body; no %{http_code trailer is needed.
    config.push_str("include = true\n");
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--proto",
            "=https",
            "--max-time",
        ])
        .arg(timeout.as_secs().max(1).to_string())
        .args(["--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                "curl is needed to reach hosted providers over HTTPS, but it is not installed"
                    .to_string()
            }
            _ => format!("cannot start curl: {e}"),
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(if err.is_empty() {
            format!("curl exited with {}", out.status)
        } else {
            err.to_string()
        });
    }
    parse_response_head(&out.stdout)
}

/// Split a raw `--include` curl response (or a plain-HTTP wire response):
/// status line, header block, body. Interim 1xx heads are skipped so the
/// final response envelope is returned.
fn parse_response_head(raw: &[u8]) -> Result<FullResponse, String> {
    let mut rest = raw;
    for _ in 0..5 {
        let head_end = rest
            .windows(4)
            .position(|w| w == b"\r\n\r\n")
            .ok_or("no http header/body separator")?;
        let head = &rest[..head_end];
        let body = &rest[head_end + 4..];
        let mut lines = head.split(|&b| b == b'\n').map(|l| {
            let l = if l.ends_with(&[b'\r']) { &l[..l.len() - 1] } else { l };
            String::from_utf8_lossy(l).into_owned()
        });
        let status_line = lines.next().unwrap_or_default();
        let status = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .ok_or("unparsable http status line")?;
        let headers: Vec<(String, String)> = lines
            .filter_map(|l| {
                l.split_once(':')
                    .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
            })
            .collect();
        if (100..200).contains(&status) {
            rest = body; // interim response: the real head follows
            continue;
        }
        return Ok(FullResponse {
            status,
            headers,
            body: body.to_vec(),
        });
    }
    Err("too many interim http responses".to_string())
}

/// Read one full plain-HTTP response from the wire: status + headers + body
/// (content-length / chunked / connection-close framings all handled, chunked
/// decoded exactly like `read_all`).
fn read_response_full(stream: &mut TcpStream) -> Result<FullResponse, String> {
    let mut reader = BufReader::new(stream);
    // skip interim 1xx heads; the final head carries the real status
    let (status, headers) = loop {
        let mut status_line = String::new();
        reader
            .read_line(&mut status_line)
            .map_err(|e| e.to_string())?;
        let status = status_line
            .split_whitespace()
            .nth(1)
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(502);
        let mut headers = Vec::new();
        let mut chunked = false;
        loop {
            let mut h = String::new();
            if reader.read_line(&mut h).map_err(|e| e.to_string())? == 0 {
                break;
            }
            let h = h.trim_end().to_string();
            if h.is_empty() {
                break;
            }
            let lower = h.to_ascii_lowercase();
            if lower.starts_with("transfer-encoding:") && lower.contains("chunked") {
                chunked = true;
            }
            if let Some((k, v)) = h.split_once(':') {
                headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
            }
        }
        if (100..200).contains(&status) {
            continue; // interim: the real head follows
        }
        break (status, (headers, chunked));
    };
    let (headers, chunked) = headers;
    let mut body = Vec::new();
    if chunked {
        loop {
            let mut size_line = String::new();
            if reader.read_line(&mut size_line).map_err(|e| e.to_string())? == 0 {
                break;
            }
            let size = usize::from_str_radix(size_line.trim().split(';').next().unwrap_or(""), 16)
                .unwrap_or(0);
            if size == 0 {
                // trailers until the blank line
                loop {
                    let mut t = String::new();
                    if reader.read_line(&mut t).map_err(|e| e.to_string())? == 0 || t == "\r\n" {
                        break;
                    }
                }
                break;
            }
            let mut chunk = vec![0u8; size];
            reader.read_exact(&mut chunk).map_err(|e| e.to_string())?;
            body.extend_from_slice(&chunk);
            let mut crlf = [0u8; 2];
            let _ = reader.read_exact(&mut crlf);
        }
    } else {
        reader.read_to_end(&mut body).map_err(|e| format!("read: {e}"))?;
    }
    Ok(FullResponse {
        status,
        headers,
        body,
    })
}

// ------------------------------------------------------------------------------------------------------------------
// Streaming requests (SSE). The body is read line by line while it arrives, and the transport can be aborted
// mid-flight: `Aborter::abort` kills the curl child (https) or shuts a socket clone down (http), which makes the
// next read fail at once — without touching the buffers the reader thread is inside. This is what a session
// interrupt does to the in-flight provider request.
// ------------------------------------------------------------------------------------------------------------------

/// The abort primitive a live transport installed: the curl child (killing it closes the pipe) or a socket
/// clone (shutting it down fails the reads on the original).
enum AbortPrim {
    Curl(std::process::Child),
    Tcp(TcpStream),
}

/// Shared abort handle for one in-flight request. Safe to call from any thread, any number of times.
pub struct Aborter {
    prim: Mutex<Option<AbortPrim>>,
    fired: std::sync::atomic::AtomicBool,
}

impl Aborter {
    /// Hands over the live transport, killing it at once when the abort already fired.
    fn install(&self, prim: AbortPrim) {
        if let Ok(mut slot) = self.prim.lock() {
            *slot = Some(prim);
        }
        if self.fired.load(std::sync::atomic::Ordering::SeqCst) {
            self.abort();
        }
    }

    /// Kills the transport this request runs on, now or as soon as it is installed.
    pub fn abort(&self) {
        self.fired.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Ok(mut slot) = self.prim.lock() {
            if let Some(prim) = slot.take() {
                match prim {
                    AbortPrim::Curl(mut child) => {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                    AbortPrim::Tcp(sock) => {
                        let _ = sock.shutdown(std::net::Shutdown::Both);
                    }
                }
            }
        }
    }
}

/// A fresh handle.
pub fn aborter() -> std::sync::Arc<Aborter> {
    std::sync::Arc::new(Aborter {
        prim: Mutex::new(None),
        fired: Default::default(),
    })
}

/// An abortable, incrementally-readable response body.
pub enum Stream {
    /// https through a curl child; the reader keeps the stdout pipe, the `Aborter` keeps the child.
    Curl {
        out: BufReader<std::process::ChildStdout>,
        aborter: std::sync::Arc<Aborter>,
    },
    /// http through a raw socket with chunked decoding; the `Aborter` keeps a socket clone for the shutdown.
    Tcp {
        body: TcpBody,
        aborter: std::sync::Arc<Aborter>,
    },
}

/// Incremental body reader over a raw TCP response (chunked or identity). The framing (`<hex>\r\n … \r\n`) is
/// interpreted with a small state machine, so logical SSE lines that span chunk boundaries reassemble cleanly.
pub struct TcpBody {
    sock: TcpStream,
    chunked: bool,
    /// Bytes still expected inside the current chunk (chunked only).
    remaining: usize,
    /// CRLF bytes still to skip before the next chunk size line.
    pending_crlf: usize,
    /// No more bytes will arrive (EOF, or the final `0` chunk was consumed).
    done: bool,
    raw: Vec<u8>,
    data: Vec<u8>,
}

impl TcpBody {
    /// Moves bytes from the socket into `data`, consuming chunk framing. Returns false when no progress was
    /// made (EOF, timeout or an abort).
    fn pump(&mut self) -> bool {
        if self.done {
            return false;
        }
        let mut read = [0u8; 4096];
        let n = match self.sock.read(&mut read) {
            Ok(n) => n,
            Err(_) => {
                self.done = true;
                return false;
            }
        };
        if n == 0 {
            self.done = true;
            return false;
        }
        self.raw.extend_from_slice(&read[..n]);
        if !self.chunked {
            self.data.extend_from_slice(&self.raw);
            self.raw.clear();
            return true;
        }
        let mut raw_pos = 0usize;
        loop {
            if self.pending_crlf > 0 {
                let take = self.pending_crlf.min(self.raw.len() - raw_pos);
                raw_pos += take;
                self.pending_crlf -= take;
                if raw_pos >= self.raw.len() {
                    break;
                }
                continue;
            }
            if self.remaining == 0 {
                // a chunk size line, or the final `0`
                let Some(idx) = self.raw[raw_pos..].iter().position(|b| *b == b'\n') else {
                    break;
                };
                let line = String::from_utf8_lossy(&self.raw[raw_pos..raw_pos + idx])
                    .trim()
                    .to_string();
                raw_pos += idx + 1;
                if line.is_empty() {
                    continue; // stray CRLF
                }
                match usize::from_str_radix(line.split(';').next().unwrap_or("0"), 16) {
                    Ok(0) => {
                        self.done = true;
                        break;
                    }
                    Ok(size) => self.remaining = size,
                    Err(_) => continue, // not a size line; ignore
                }
                if raw_pos >= self.raw.len() {
                    break;
                }
                continue;
            }
            let take = self.remaining.min(self.raw.len() - raw_pos);
            self.data
                .extend_from_slice(&self.raw[raw_pos..raw_pos + take]);
            raw_pos += take;
            self.remaining -= take;
            if self.remaining == 0 {
                self.pending_crlf = 2; // the CRLF after a chunk's data
            }
            if raw_pos >= self.raw.len() {
                break;
            }
        }
        self.raw.drain(..raw_pos);
        true
    }

    /// The next LF-terminated line without its newline, or None at end of body. A final line without a newline
    /// is still returned.
    fn next_line(&mut self) -> Option<String> {
        loop {
            if let Some(idx) = self.data.iter().position(|b| *b == b'\n') {
                let line = String::from_utf8_lossy(&self.data[..idx])
                    .trim_end_matches('\r')
                    .to_string();
                self.data.drain(..idx + 1);
                return Some(line);
            }
            if self.done || !self.pump() {
                if self.data.is_empty() {
                    return None;
                }
                let line = String::from_utf8_lossy(&self.data)
                    .trim_end_matches('\r')
                    .to_string();
                self.data.clear();
                return Some(line);
            }
        }
    }
}

impl Stream {
    /// The next line of the body, or None when the stream ended (EOF or an abort made the read fail).
    pub fn next_line(&mut self) -> Option<String> {
        match self {
            Stream::Curl { out, .. } => {
                let mut line = String::new();
                match out.read_line(&mut line) {
                    Ok(0) => None,
                    Ok(_) => Some(line.trim_end_matches(['\r', '\n']).to_string()),
                    Err(_) => None,
                }
            }
            Stream::Tcp { body, .. } => body.next_line(),
        }
    }

    /// Drops the transport at once: the curl child is killed, the socket is shut down. The next `next_line`
    /// returns None.
    pub fn abort(&mut self) {
        match self {
            Stream::Curl { aborter, .. } | Stream::Tcp { aborter, .. } => aborter.abort(),
        }
    }
}

/// One streaming request: opens the transport, parses the status line and headers, and returns the body stream.
/// Unlike [`request`], the caller reads the body while it arrives (`Stream::next_line`) and may
/// [`Aborter::abort`] it from anywhere. `abort` is the handle the caller shares (for example with the session
/// interrupt handler); the transport installs itself into it.
pub fn stream_request(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
    abort: &std::sync::Arc<Aborter>,
) -> Result<(u16, Stream), String> {
    let (tls, host, port, path) =
        split_url(url).ok_or_else(|| format!("not an http(s) URL: {url}"))?;
    if tls {
        return stream_curl(method, url, headers, body, timeout, abort);
    }
    let mut sock = TcpStream::connect((host.as_str(), port))
        .map_err(|e| format!("connect {host}:{port}: {e}"))?;
    sock.set_read_timeout(Some(timeout)).ok();
    sock.set_write_timeout(Some(timeout)).ok();
    let mut req = format!("{method} {path} HTTP/1.1\r\nhost: {host}:{port}\r\nconnection: close\r\naccept: text/event-stream\r\n");
    for (name, value) in headers {
        req.push_str(&format!("{name}: {value}\r\n"));
    }
    if let Some(body) = body {
        req.push_str(&format!(
            "content-type: application/json\r\ncontent-length: {}\r\n",
            body.len()
        ));
    }
    req.push_str("\r\n");
    if let Some(body) = body {
        req.push_str(body);
    }
    sock.write_all(req.as_bytes()).map_err(|e| e.to_string())?;
    if let Ok(clone) = sock.try_clone() {
        abort.install(AbortPrim::Tcp(clone));
    }
    // headers, one byte at a time, so nothing past the blank line is lost (a buffered reader would swallow
    // the first body bytes into its internal buffer)
    let mut head = Vec::new();
    loop {
        let mut one = [0u8; 1];
        match sock.read(&mut one) {
            Ok(1) => head.push(one[0]),
            _ => return Err("connection closed before the response headers were complete".into()),
        }
        if head.ends_with(b"\r\n\r\n") || head.ends_with(b"\n\n") {
            break;
        }
        if head.len() > 64 * 1024 {
            return Err("response headers too large".into());
        }
    }
    let head = String::from_utf8_lossy(&head).into_owned();
    let mut lines = head.split('\n');
    let status_line = lines.next().unwrap_or_default();
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(500);
    let mut chunked = false;
    for h in lines {
        let h = h.trim_end_matches('\r').trim_end().to_ascii_lowercase();
        if h.starts_with("transfer-encoding:") && h.contains("chunked") {
            chunked = true;
        }
    }
    Ok((
        status,
        Stream::Tcp {
            body: TcpBody {
                sock,
                chunked,
                remaining: 0,
                pending_crlf: 0,
                done: false,
                raw: Vec::new(),
                data: Vec::new(),
            },
            aborter: abort.clone(),
        },
    ))
}

/// The curl config that carries the request, including the `include` flag that makes curl print the status line
/// and headers in front of the body.
fn stream_curl_config(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
) -> String {
    // `include` is a boolean curl option: in a config file it stands alone (`include`, not `include = true`,
    // which curl rejects with "had unsupported trailing garbage" before it ever connects).
    let mut config = format!(
        "url = {}\nrequest = {}\ninclude\n",
        curl_quote(url),
        curl_quote(method)
    );
    config.push_str("header = \"accept: text/event-stream\"\n");
    for (name, value) in headers {
        config.push_str(&format!(
            "header = {}\n",
            curl_quote(&format!("{name}: {value}"))
        ));
    }
    if let Some(body) = body {
        config.push_str("header = \"content-type: application/json\"\n");
        config.push_str(&format!("data-binary = {}\n", curl_quote(body)));
    }
    config
}

/// https streaming through curl: `-i` puts the status line and headers in front of the body, `-N` keeps every
/// byte unbuffered, and the request travels on stdin as a config file (no secret in the process list).
fn stream_curl(
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    timeout: Duration,
    abort: &std::sync::Arc<Aborter>,
) -> Result<(u16, Stream), String> {
    use std::process::{ChildStdout, Command, Stdio};
    let config = stream_curl_config(method, url, headers, body);
    let mut child = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--no-buffer",
            "--proto",
            "=https",
            "--max-time",
        ])
        .arg(timeout.as_secs().max(1).to_string())
        .args(["--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => {
                "curl is needed to reach hosted providers over HTTPS, but it is not installed"
                    .to_string()
            }
            _ => format!("cannot start curl: {e}"),
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    // Drain stderr on a thread: curl writes its diagnosis there and a full pipe would block it. The text is
    // collected for the header failure below, so a curl that exits early no longer leaves an opaque error.
    let (err_tx, err_rx) = std::sync::mpsc::channel::<String>();
    if let Some(mut err) = child.stderr.take() {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = err.read_to_end(&mut buf);
            let _ = err_tx.send(String::from_utf8_lossy(&buf).trim().to_string());
        });
    }
    let stdout: ChildStdout = child.stdout.take().ok_or("curl produced no output pipe")?;
    abort.install(AbortPrim::Curl(child));
    let mut out = BufReader::new(stdout);
    // the header block: `HTTP/... <status> ...` up to the blank line
    let mut status = 0u16;
    loop {
        let mut line = String::new();
        let n = out.read_line(&mut line).map_err(|e| e.to_string())?;
        if n == 0 {
            // curl is gone; its stderr says why (bad option, TLS/proxy failure, timeout). Wait briefly for the
            // draining thread to hand it over.
            let detail = err_rx
                .recv_timeout(Duration::from_secs(1))
                .unwrap_or_default();
            return Err(if detail.is_empty() {
                "curl closed before sending headers".into()
            } else {
                format!("curl closed before sending headers: {detail}")
            });
        }
        let trimmed = line.trim();
        if trimmed.is_empty() {
            break;
        }
        if status == 0 {
            status = trimmed
                .split_whitespace()
                .nth(1)
                .and_then(|s| s.parse::<u16>().ok())
                .unwrap_or(500);
        }
    }
    Ok((
        status,
        Stream::Curl {
            out,
            aborter: abort.clone(),
        },
    ))
}

// ------------------------------------------------------------------------------------------------------------------
// Web pages for the agent's `webfetch` / `websearch` tools: a redirect-following page fetch (status, content type
// and final URL kept), an HTML-to-Markdown converter, and a DuckDuckGo results parser. Std-only; curl does the HTTP(S).
// ------------------------------------------------------------------------------------------------------------------

const BROWSER_UA: &str =
    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0 Safari/537.36 romacode";

/// A fetched page: the response after redirects.
#[derive(Clone, Debug)]
pub struct Page {
    pub status: u16,
    pub content_type: String,
    pub final_url: String,
    pub body: String,
    /// True when the body is not text (an image, a PDF, an archive …) and `body` is empty.
    pub binary: bool,
}

/// GET with up to 5 redirects, compression, a browser user agent and an 8 MB cap. Only http(s) URLs.
pub fn get_page(url: &str, timeout: Duration) -> Result<Page, String> {
    use std::process::{Command, Stdio};
    if !(url.starts_with("http://") || url.starts_with("https://")) || split_url(url).is_none() {
        return Err(format!("not an http(s) URL: {url}"));
    }
    let out = Command::new("curl")
        .args([
            "--silent",
            "--show-error",
            "--location",
            "--max-redirs",
            "5",
            "--proto",
            "=http,https",
            "--proto-redir",
            "=http,https",
            "--noproxy",
            "127.0.0.1,localhost,::1",
            "--compressed",
            "--max-filesize",
            "8000000",
            "--user-agent",
            BROWSER_UA,
            "--header",
            "accept: text/html,application/xhtml+xml,text/markdown,text/plain,application/json;q=0.9,*/*;q=0.5",
            "--header",
            "accept-language: en-US,en;q=0.9",
            "--max-time",
        ])
        .arg(timeout.as_secs().max(1).to_string())
        .args(["--write-out", "\n%{http_code}\t%{content_type}\t%{url_effective}", "--url", url])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "curl is needed to fetch web pages but is not installed".to_string(),
            _ => format!("cannot start curl: {e}"),
        })?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        return Err(if err.is_empty() { format!("curl exited with {}", out.status) } else { err.to_string() });
    }
    let split = out.stdout.iter().rposition(|&b| b == b'\n').ok_or("curl returned no status")?;
    let trailer = String::from_utf8_lossy(&out.stdout[split + 1..]).into_owned();
    let mut parts = trailer.trim().splitn(3, '\t');
    let status = parts.next().and_then(|s| s.parse::<u16>().ok()).ok_or("curl returned no status")?;
    let content_type = parts.next().unwrap_or("").to_string();
    let final_url = parts.next().filter(|u| !u.is_empty()).unwrap_or(url).to_string();
    let ct = content_type.to_ascii_lowercase();
    let textual = ct.is_empty()
        || ct.starts_with("text/")
        || ["json", "xml", "javascript", "yaml", "toml", "x-sh", "csv", "markdown"].iter().any(|k| ct.contains(k));
    let (body, binary) = if textual {
        (String::from_utf8_lossy(&out.stdout[..split]).into_owned(), false)
    } else {
        (String::new(), true)
    };
    Ok(Page { status, content_type, final_url, body, binary })
}

/// The five named and the common typographic entities, plus `&#N;` / `&#xH;`.
pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let decoded = rest[1..].find(';').filter(|&e| e <= 10).and_then(|e| {
            let name = &rest[1..1 + e];
            let ch = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                "nbsp" => Some(' '),
                "mdash" => Some('—'),
                "ndash" => Some('–'),
                "hellip" => Some('…'),
                "copy" => Some('©'),
                "reg" => Some('®'),
                "trade" => Some('™'),
                "rsquo" | "lsquo" => Some('\''),
                "rdquo" | "ldquo" => Some('"'),
                "laquo" => Some('«'),
                "raquo" => Some('»'),
                "middot" => Some('·'),
                "bull" => Some('•'),
                "times" => Some('×'),
                "rarr" => Some('→'),
                "larr" => Some('←'),
                n if n.starts_with("#x") || n.starts_with("#X") => {
                    u32::from_str_radix(&n[2..], 16).ok().and_then(char::from_u32)
                }
                n if n.starts_with('#') => n[1..].parse::<u32>().ok().and_then(char::from_u32),
                _ => None,
            };
            ch.map(|c| (c, e + 2))
        });
        match decoded {
            Some((c, len)) => {
                out.push(c);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Resolves `href` against the page URL `base`; `None` for fragments, `javascript:` and `data:` links.
pub fn resolve_url(base: &str, href: &str) -> Option<String> {
    let href = href.trim();
    if href.is_empty() || href.starts_with('#') {
        return None;
    }
    let lower = href.to_ascii_lowercase();
    if lower.starts_with("javascript:") || lower.starts_with("data:") {
        return None;
    }
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:") || lower.starts_with("tel:") {
        return Some(href.to_string());
    }
    let scheme_end = base.find("://")? + 3;
    let origin_end = base[scheme_end..].find('/').map(|i| i + scheme_end).unwrap_or(base.len());
    let origin = &base[..origin_end];
    if let Some(rest) = href.strip_prefix("//") {
        return Some(format!("{}//{}", &base[..scheme_end - 2], rest));
    }
    if href.starts_with('/') {
        return Some(format!("{origin}{href}"));
    }
    let path = &base[origin_end..];
    let path = path.split(['?', '#']).next().unwrap_or("");
    let dir = path.rfind('/').map(|i| &path[..=i]).unwrap_or("/");
    let mut segments: Vec<&str> = dir.split('/').filter(|s| !s.is_empty()).collect();
    let (target, tail) = match href.find(['?', '#']) {
        Some(i) => (&href[..i], &href[i..]),
        None => (href, ""),
    };
    let mut file = "";
    let parts: Vec<&str> = target.split('/').collect();
    for (i, part) in parts.iter().enumerate() {
        match *part {
            "." | "" if i + 1 < parts.len() => {}
            ".." => {
                segments.pop();
            }
            p if i + 1 == parts.len() => file = p,
            p => segments.push(p),
        }
    }
    let mut url = format!("{origin}/{}", segments.join("/"));
    if !segments.is_empty() {
        url.push('/');
    }
    url.push_str(file);
    url.push_str(tail);
    Some(url)
}

/// Removes every `<name …>…</name>` element (and comments) from `html`.
fn strip_elements(html: &str, names: &[&str]) -> String {
    let lower = html.to_ascii_lowercase();
    let mut out = String::with_capacity(html.len());
    let mut i = 0;
    'outer: while i < html.len() {
        if lower[i..].starts_with("<!--") {
            i = lower[i + 4..].find("-->").map(|e| i + 4 + e + 3).unwrap_or(html.len());
            continue;
        }
        if lower.as_bytes()[i] == b'<' {
            for name in names {
                let open = format!("<{name}");
                if lower[i..].starts_with(&open)
                    && lower[i + open.len()..].chars().next().is_some_and(|c| c == '>' || c == '/' || c.is_whitespace())
                {
                    let close = format!("</{name}");
                    let end = lower[i..]
                        .find(&close)
                        .and_then(|c| lower[i + c..].find('>').map(|g| i + c + g + 1))
                        .unwrap_or(html.len());
                    i = end;
                    continue 'outer;
                }
            }
        }
        let ch_len = html[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1);
        out.push_str(&html[i..i + ch_len]);
        i += ch_len;
    }
    out
}

/// Inner HTML of the first `<tag …>…</tag>`.
fn inner_of(html: &str, tag: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let open = format!("<{tag}");
    let mut from = 0;
    let start = loop {
        let i = lower[from..].find(&open)? + from;
        if lower[i + open.len()..].chars().next().is_some_and(|c| c == '>' || c.is_whitespace()) {
            break i;
        }
        from = i + open.len();
    };
    let body = lower[start..].find('>')? + start + 1;
    let end = lower[body..].find(&format!("</{tag}")).map(|e| e + body).unwrap_or(html.len());
    Some(html[body..end].to_string())
}

/// Attribute value of `name` in a tag's attribute text.
fn attribute(attrs: &str, name: &str) -> Option<String> {
    let lower = attrs.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name) {
        let at = from + i;
        from = at + name.len();
        let before_ok = at == 0 || lower.as_bytes()[at - 1].is_ascii_whitespace();
        let rest = attrs[from..].trim_start();
        if !before_ok || !rest.starts_with('=') {
            continue;
        }
        let value = rest[1..].trim_start();
        return Some(decode_entities(&match value.chars().next() {
            Some(q @ ('"' | '\'')) => value[1..].split(q).next().unwrap_or("").to_string(),
            _ => value.split(|c: char| c.is_whitespace() || c == '>').next().unwrap_or("").to_string(),
        }));
    }
    None
}

/// What the converter found besides the text.
pub struct Converted {
    pub title: Option<String>,
    pub markdown: String,
    pub links: Vec<(String, String)>,
}

/// HTML → Markdown: headings, paragraphs, lists, links (made absolute), emphasis, code, quotes, tables, images' alt
/// text. Scripts, styles, comments, `<head>` noise and (when a page has `<main>` or `<article>`) the chrome around
/// the main content are dropped.
pub fn html_to_markdown(html: &str, base: &str) -> Converted {
    let title = inner_of(html, "title")
        .map(|t| decode_entities(&t).split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|t| !t.is_empty());
    let mut body = inner_of(html, "body").unwrap_or_else(|| html.to_string());
    for tag in ["main", "article"] {
        if let Some(inner) = inner_of(&body, tag).filter(|m| m.len() > 400) {
            body = inner;
            break;
        }
    }
    let body = strip_elements(&body, &["script", "style", "noscript", "svg", "template", "iframe", "head", "canvas"]);
    // page chrome goes too, unless that would leave nothing
    let trimmed = strip_elements(&body, &["nav", "footer", "aside"]);
    let body = if plain(&trimmed).is_empty() { body } else { trimmed };

    let mut out = String::new();
    let mut links: Vec<(String, String)> = Vec::new();
    let mut lists: Vec<Option<usize>> = Vec::new(); // None = bullet, Some(n) = next ordinal
    let mut anchors: Vec<(Option<String>, usize)> = Vec::new();
    let mut pre = 0usize;
    let mut quote = 0usize;

    fn blank(out: &mut String) {
        let t = out.trim_end_matches([' ', '\t']).len();
        out.truncate(t);
        if out.is_empty() || out.ends_with("\n\n") {
            return;
        }
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
    }
    fn newline(out: &mut String) {
        let t = out.trim_end_matches([' ', '\t']).len();
        out.truncate(t);
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
    }

    let mut rest = body.as_str();
    while let Some(lt) = rest.find('<') {
        let text = &rest[..lt];
        push_text(&mut out, text, pre > 0, quote);
        rest = &rest[lt..];
        // the tag ends at the first `>` outside quotes
        let mut end = None;
        let mut q: Option<char> = None;
        for (i, c) in rest.char_indices().skip(1) {
            match (q, c) {
                (None, '"' | '\'') => q = Some(c),
                (Some(open), c) if c == open => q = None,
                (None, '>') => {
                    end = Some(i);
                    break;
                }
                _ => {}
            }
        }
        let Some(end) = end else {
            rest = "";
            break;
        };
        let tag = &rest[1..end];
        rest = &rest[end + 1..];
        let closing = tag.starts_with('/');
        let tag = tag.trim_start_matches('/').trim_end_matches('/');
        let (name, attrs) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let name = name.to_ascii_lowercase();
        match (name.as_str(), closing) {
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", false) => {
                blank(&mut out);
                out.push_str(&"#".repeat(name[1..].parse::<usize>().unwrap_or(1)));
                out.push(' ');
            }
            ("h1" | "h2" | "h3" | "h4" | "h5" | "h6", true) => blank(&mut out),
            ("p" | "div" | "section" | "header" | "figure" | "figcaption" | "dl" | "details" | "summary" | "form" | "fieldset", _) => {
                blank(&mut out)
            }
            ("br", _) => out.push_str(if pre > 0 { "\n" } else { "  \n" }),
            ("hr", _) => {
                blank(&mut out);
                out.push_str("---");
                blank(&mut out);
            }
            ("ul", false) => {
                if lists.is_empty() { blank(&mut out) } else { newline(&mut out) }
                lists.push(None);
            }
            ("ol", false) => {
                if lists.is_empty() { blank(&mut out) } else { newline(&mut out) }
                lists.push(Some(1));
            }
            ("ul" | "ol", true) => {
                lists.pop();
                if lists.is_empty() { blank(&mut out) } else { newline(&mut out) }
            }
            ("li", false) => {
                newline(&mut out);
                out.push_str(&"  ".repeat(lists.len().saturating_sub(1)));
                match lists.last_mut() {
                    Some(Some(n)) => {
                        out.push_str(&format!("{n}. "));
                        *n += 1;
                    }
                    _ => out.push_str("- "),
                }
            }
            ("dt" | "dd" | "tr" | "li", _) => newline(&mut out),
            ("table", _) => blank(&mut out),
            ("td" | "th", false) => {
                if out.ends_with('\n') || out.is_empty() {
                    out.push_str("| ");
                } else {
                    out.push_str(" | ");
                }
            }
            ("blockquote", false) => {
                blank(&mut out);
                quote += 1;
                out.push_str("> ");
            }
            ("blockquote", true) => {
                quote = quote.saturating_sub(1);
                blank(&mut out);
            }
            ("pre", false) => {
                blank(&mut out);
                out.push_str("```\n");
                pre += 1;
            }
            ("pre", true) => {
                pre = pre.saturating_sub(1);
                newline(&mut out);
                out.push_str("```");
                blank(&mut out);
            }
            ("code" | "kbd" | "samp" | "tt", _) if pre == 0 => out.push('`'),
            ("strong" | "b", _) => out.push_str("**"),
            ("em" | "i", _) => out.push('*'),
            ("img", false) => {
                if let Some(alt) = attribute(attrs, "alt").filter(|a| !a.trim().is_empty()) {
                    let src = attribute(attrs, "src").and_then(|s| resolve_url(base, &s));
                    match src {
                        Some(src) if !src.starts_with("data:") => out.push_str(&format!("![{}]({src})", alt.trim())),
                        _ => out.push_str(alt.trim()),
                    }
                }
            }
            ("a", false) => {
                let href = attribute(attrs, "href").and_then(|h| resolve_url(base, &h));
                anchors.push((href, out.len()));
            }
            ("a", true) => {
                if let Some((href, start)) = anchors.pop() {
                    // blank lines inside the link may have trimmed `out` below where it opened
                    let mut start = start.min(out.len());
                    while !out.is_char_boundary(start) {
                        start -= 1;
                    }
                    let label = out[start..].trim().to_string();
                    if let (Some(href), false) = (href, label.is_empty()) {
                        out.truncate(start);
                        out.push_str(&format!("[{}]({href})", label.replace('\n', " ")));
                        if !links.iter().any(|(_, u)| *u == href) {
                            links.push((label.replace('\n', " "), href));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    push_text(&mut out, rest, pre > 0, quote);

    // tidy: trailing spaces, runs of blank lines
    let mut tidy = String::with_capacity(out.len());
    let mut blanks = 0;
    for line in out.lines() {
        let line = line.trim_end();
        if line.is_empty() || line == ">" {
            blanks += 1;
            if blanks > 1 {
                continue;
            }
        } else {
            blanks = 0;
        }
        tidy.push_str(line);
        tidy.push('\n');
    }
    Converted { title, markdown: tidy.trim().to_string(), links }
}

fn push_text(out: &mut String, text: &str, pre: bool, quote: usize) {
    if text.is_empty() {
        return;
    }
    let text = decode_entities(text);
    if pre {
        out.push_str(&text);
        return;
    }
    let mut first = true;
    for word in text.split_whitespace() {
        let need_space = !first || text.starts_with(char::is_whitespace);
        if need_space && !out.is_empty() && !out.ends_with([' ', '\n', '[', '(']) {
            out.push(' ');
        }
        if quote > 0 && out.ends_with('\n') {
            out.push_str("> ");
        }
        out.push_str(word);
        first = false;
    }
    if !first && text.ends_with(char::is_whitespace) && !out.ends_with([' ', '\n']) {
        out.push(' ');
    }
}

/// Percent-encodes a query-string value.
pub fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() && text.is_char_boundary(i + 1) && text.is_char_boundary(i + 3) {
            if let Ok(v) = u8::from_str_radix(&text[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchHit {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

fn plain(html: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' => inside = false,
            c if !inside => out.push(c),
            _ => {}
        }
    }
    decode_entities(&out).split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Parses the results of `html.duckduckgo.com/html/` (ads dropped, redirect links unwrapped).
pub fn parse_duckduckgo(html: &str) -> Vec<SearchHit> {
    let marks: Vec<usize> = html.match_indices("result__a\"").map(|(i, _)| i).collect();
    let mut hits: Vec<SearchHit> = Vec::new();
    for (n, &at) in marks.iter().enumerate() {
        let limit = marks.get(n + 1).copied().unwrap_or(html.len());
        let tag_start = html[..at].rfind("<a").unwrap_or(0);
        let Some(tag_end) = html[at..].find('>').map(|e| at + e) else { break };
        let attrs = &html[(tag_start + 2).min(tag_end)..tag_end];
        let after = &html[tag_end + 1..];
        let title = plain(&after[..after.find("</a>").unwrap_or(after.len())]);
        let block_end = limit.max(tag_end + 1);
        let block = &html[tag_end + 1..block_end];
        let snippet = block
            .find("result__snippet")
            .and_then(|s| {
                let open = block[s..].find('>')? + s + 1;
                let close = block[open..].find("</a>").map(|c| c + open).unwrap_or(block.len());
                Some(plain(&block[open..close]))
            })
            .unwrap_or_default();
        let mut url = attribute(attrs, "href").unwrap_or_default();
        if let Some(p) = url.find("uddg=") {
            url = percent_decode(url[p + 5..].split('&').next().unwrap_or(""));
        } else if url.starts_with("//") {
            url = format!("https:{url}");
        }
        let is_ad = url.contains("duckduckgo.com/y.js") || url.contains("ad_provider");
        if url.starts_with("http") && !title.is_empty() && !is_ad && !hits.iter().any(|h| h.url == url) {
            hits.push(SearchHit { title, url, snippet });
        }
    }
    hits
}

fn host_of(url: &str) -> String {
    split_url(url).map(|(_, h, _, _)| h.to_ascii_lowercase()).unwrap_or_default()
}

fn domain_matches(host: &str, domain: &str) -> bool {
    let d = domain.trim().trim_start_matches("www.").to_ascii_lowercase();
    !d.is_empty() && (host == d || host.ends_with(&format!(".{d}")) || host == format!("www.{d}"))
}

/// Web search through DuckDuckGo's HTML endpoint (no key needed). `allow` keeps only those domains, `block` drops
/// them; `limit` caps the hits.
pub fn web_search(query: &str, limit: usize, allow: &[String], block: &[String], timeout: Duration) -> Result<Vec<SearchHit>, String> {
    let mut search = query.to_string();
    for domain in allow.iter().filter(|d| !d.trim().is_empty()).take(1) {
        search = format!("{search} site:{}", domain.trim());
    }
    let url = format!("https://html.duckduckgo.com/html/?q={}", percent_encode(&search));
    let page = get_page(&url, timeout)?;
    if page.status == 202 || page.body.contains("anomaly-modal") {
        return Err("the search engine asked for a human check (rate limited); try again in a minute or use webfetch on a known URL".into());
    }
    if !(200..300).contains(&page.status) {
        return Err(format!("search failed: HTTP {}", page.status));
    }
    let hits = parse_duckduckgo(&page.body)
        .into_iter()
        .filter(|h| {
            let host = host_of(&h.url);
            (allow.is_empty() || allow.iter().any(|d| domain_matches(&host, d)))
                && !block.iter().any(|d| domain_matches(&host, d))
        })
        .take(limit.max(1))
        .collect();
    Ok(hits)
}

#[cfg(test)]
mod web_tests {
    use super::*;

    #[test]
    fn converts_html_to_markdown() {
        let html = r##"<html><head><title>My &amp; Page</title><style>p{}</style></head><body>
        <nav>menu</nav><h1>Hello</h1><p>See <a href="/docs/x">the <b>docs</b></a> and <a href="#top">top</a>.</p>
        <ul><li>one</li><li>two <code>x</code></li></ul><pre>let a = 1;
let b = 2;</pre><script>evil()</script></body></html>"##;
        let c = html_to_markdown(html, "https://example.com/a/b");
        assert_eq!(c.title.as_deref(), Some("My & Page"));
        assert!(c.markdown.contains("# Hello"), "{}", c.markdown);
        assert!(c.markdown.contains("[the **docs**](https://example.com/docs/x)"), "{}", c.markdown);
        assert!(c.markdown.contains("- one\n- two `x`"), "{}", c.markdown);
        assert!(c.markdown.contains("```\nlet a = 1;\nlet b = 2;\n```"), "{}", c.markdown);
        assert!(!c.markdown.contains("evil") && !c.markdown.contains("menu") && !c.markdown.contains("](#"));
        assert_eq!(c.links.len(), 1);
    }

    #[test]
    fn resolves_relative_urls() {
        let b = "https://x.io/a/b/c.html?q=1";
        assert_eq!(resolve_url(b, "d.html").unwrap(), "https://x.io/a/b/d.html");
        assert_eq!(resolve_url(b, "../d").unwrap(), "https://x.io/a/d");
        assert_eq!(resolve_url(b, "/r").unwrap(), "https://x.io/r");
        assert_eq!(resolve_url(b, "//cdn.io/z").unwrap(), "https://cdn.io/z");
        assert!(resolve_url(b, "#frag").is_none() && resolve_url(b, "javascript:void(0)").is_none());
    }

    #[test]
    fn decodes_entities_and_percent() {
        assert_eq!(decode_entities("a &lt;b&gt; &#65;&#x42; &bogus; &amp;"), "a <b> AB &bogus; &");
        assert_eq!(percent_decode("https%3A%2F%2Fa.io%2Fx%3Fq%3D1"), "https://a.io/x?q=1");
        assert_eq!(percent_encode("rust async/await"), "rust+async%2Fawait");
    }

    #[test]
    fn link_across_blocks_does_not_panic() {
        let c = html_to_markdown("<body><p>x <a href=\"/a\"> <div>inner</div> </a> y</p></body>", "https://e.io/");
        assert!(c.markdown.contains("inner"), "{}", c.markdown);
    }

    #[test]
    fn ddg_href_before_class() {
        let html = r#"<a href="https://a.io/1" class="result__a">One</a><a href="https://b.io/2" class="result__a">Two</a>"#;
        let urls: Vec<_> = parse_duckduckgo(html).into_iter().map(|h| h.url).collect();
        assert_eq!(urls, ["https://a.io/1", "https://b.io/2"]);
    }

    #[test]
    fn parses_duckduckgo_results() {
        let html = r#"<div class="result"><a rel="nofollow" class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fdoc.rust-lang.org%2Fbook%2F&amp;rut=abc">The Rust <b>Book</b></a>
        <a class="result__snippet" href="x">Learn &amp; build</a></div>
        <div class="result"><a class="result__a" href="https://duckduckgo.com/y.js?ad_provider=x">Ad</a></div>
        <div class="result"><a class="result__a" href="https://example.org/p">Second</a><a class="result__snippet">snip two</a></div>"#;
        let hits = parse_duckduckgo(html);
        assert_eq!(hits.len(), 2, "{hits:?}");
        assert_eq!(hits[0], SearchHit { title: "The Rust Book".into(), url: "https://doc.rust-lang.org/book/".into(), snippet: "Learn & build".into() });
        assert_eq!(hits[1].url, "https://example.org/p");
        assert_eq!(hits[1].snippet, "snip two");
    }
}

#[cfg(test)]
mod page_tests {
    use super::*;
    use std::io::{Read, Write};

    /// A one-shot local server: `/old` redirects to `/new`, which serves a small HTML page.
    #[test]
    fn get_page_follows_redirects_and_converts() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for stream in listener.incoming().take(2) {
                let mut stream = stream.unwrap();
                let mut buf = [0u8; 2048];
                let n = stream.read(&mut buf).unwrap();
                let req = String::from_utf8_lossy(&buf[..n]).into_owned();
                let reply = if req.starts_with("GET /old") {
                    "HTTP/1.1 302 Found\r\nlocation: /new\r\ncontent-length: 0\r\nconnection: close\r\n\r\n".to_string()
                } else {
                    let body = "<html><head><title>Hi</title></head><body><h2>Sub</h2><p>Go <a href=\"next\">next</a></p></body></html>";
                    format!("HTTP/1.1 200 OK\r\ncontent-type: text/html; charset=utf-8\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}", body.len())
                };
                stream.write_all(reply.as_bytes()).unwrap();
            }
        });
        let page = get_page(&format!("http://127.0.0.1:{port}/old"), Duration::from_secs(10)).unwrap();
        assert_eq!(page.status, 200);
        assert!(page.final_url.ends_with("/new"), "{}", page.final_url);
        assert!(page.content_type.starts_with("text/html"));
        let c = html_to_markdown(&page.body, &page.final_url);
        assert_eq!(c.title.as_deref(), Some("Hi"));
        assert!(c.markdown.contains("## Sub") && c.markdown.contains(&format!("[next](http://127.0.0.1:{port}/next)")), "{}", c.markdown);
    }
}
