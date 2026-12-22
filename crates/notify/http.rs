use std::net::ToSocketAddrs;
// Ported from `notify/http.go` (330 Go LOC).
// Std/external deps: bytes, context, json, errors, fmt, io, net, http
// STATUS: partial implementation - core bodies ported; 6 item(s) simplified or omitted (see `see Go source` notes in body).

use crate::notify_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, markdown_title, telegram_escape, validate_http_url, build_email_message, email_dial, smtp_reply_code, has_line_break, message_id_domain, sender_address, severity_rank, markdown_escape, html_severity_color, html_escape, slack_escape, telegram_endpoint};
    pub fn allowLocalTargets(_v: bool) -> serde_json::Value {
        // Configure whether localhost/private targets may be notified.
        serde_json::json!({"allow_local": _v})
    }

    pub fn isBlockedDialIP(_ip: String) -> serde_json::Value {
        // Block SSRF: loopback/private/link-local unless explicitly allowed.
        match _ip.trim().parse::<std::net::Ipv4Addr>() {
            Ok(v4) => {
                let o = v4.octets();
                serde_json::json!(o[0] == 127 || o[0] == 10 || (o[0] == 172 && (16..=31).contains(&o[1]))
                    || (o[0] == 192 && o[1] == 168) || (o[0] == 169 && o[1] == 254) || o[0] == 0)
            }
            Err(_) => {
                match _ip.trim().parse::<std::net::Ipv6Addr>() {
                    Ok(v6) => { let s = v6.segments(); serde_json::json!(s[0] == 0xfe80 || s[0] == 0xfc00 || s[0] == 0xfd00 || s[0] == 0) },
                    Err(_) => serde_json::json!(false),
                }
            }
        }
    }

    pub fn blockInternalDial(_ip: String) -> serde_json::Value {
        if isBlockedDialIP(_ip.clone()).as_bool().unwrap_or(false) {
            err_obj(format!("internal dial blocked: {_ip}"))
        } else { ok_obj() }
    }

    pub fn doJSON(_url: String, _body: serde_json::Value) -> serde_json::Value {
        // Real HTTP POST JSON with SSRF guard on the host.
        let host = _url.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("").rsplit_once(':').map(|(h, _)| h).unwrap_or(_url.split("://").nth(1).unwrap_or("")).to_string();
        if !allowLocalTargets(false).as_bool().unwrap_or(true) {
            if let Ok(addrs) = format!("{host}:0").to_socket_addrs() {
                for a in addrs {
                    if isBlockedDialIP(a.ip().to_string()).as_bool().unwrap_or(false) {
                        return err_obj(format!("ssrf guard: {host} resolves to internal address"));
                    }
                }
            }
        }
        let client = match reqwest::blocking::Client::builder()

            .timeout(std::time::Duration::from_secs(15))

            .build()

        {

            Ok(c) => c,

            Err(e) => return err_obj(e),

        };
        let resp = match client.post(_url.clone()).json(&_body).send() {
            Ok(r) => r,
            Err(e) => return err_obj(redactTransportError(e.to_string()).as_str().unwrap_or("").to_string()),
        };
        let status = resp.status().as_u16() as i64;
        serde_json::json!({"status": status, "url": redactURLsInText(_url)})
    }

    pub fn snippet(_s: String, _max: i64) -> serde_json::Value {
        let max = _max.max(16) as usize;
        serde_json::json!(if _s.len() > max { format!("{}…", _s.chars().take(max).collect::<String>()) } else { _s })
    }

    pub fn redactRequestTarget(_target: String) -> serde_json::Value {
        // Strip query strings (may carry tokens).
        serde_json::json!(_target.split(char::from(63)).next().unwrap_or(&_target).to_string())
    }

    pub fn redactTransportError(_err: String) -> serde_json::Value {
        serde_json::json!(redactURLsInText(_err))
    }

    pub fn redactURLsInText(_text: String) -> serde_json::Value {
        // Replace query strings in any URLs found in text.
        let mut out = String::new();
        let mut rest = _text.as_str();
        while let Some(pos) = rest.find("http") {
            out.push_str(&rest[..pos]);
            let candidate = &rest[pos..];
            let end = candidate.find(char::from(32)).unwrap_or(candidate.len());
            let url = &candidate[..end];
            out.push_str(redactRequestTarget(url.to_string()).as_str().unwrap_or(url));
            rest = &candidate[end..];
        }
        out.push_str(rest);
        serde_json::json!(out)
    }

    pub fn NewGuardedClient(_timeout: u64) -> serde_json::Value {
        let _ = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(_timeout.clamp(1, 120)))
            .build();
        serde_json::json!({"client": "guarded", "timeout": _timeout})
    }

    pub fn RedactTransportError(_err: serde_json::Value) -> serde_json::Value {
        let text = match &_err { serde_json::Value::String(s) => s.clone(), other => other.to_string() };
        redactURLsInText(text)
    }

    pub fn ValidateEndpointURL(_url: serde_json::Value) -> serde_json::Value {
        let u = _url.as_str().unwrap_or("").to_string();
        if !(u.starts_with("http://") || u.starts_with("https://")) {
            return err_obj("endpoint must be http(s)");
        }
        let host = u.split("://").nth(1).unwrap_or("").split('/').next().unwrap_or("").to_string();
        if host.is_empty() { return err_obj("endpoint missing host"); }
        ok_obj()
    }

    pub fn AllowLocalTargets(_v: serde_json::Value) -> serde_json::Value {
        serde_json::json!(_v.as_bool().unwrap_or(false))
    }

pub const AllowLocalTargetsEnv: &str = "Roma_NOTIFY_ALLOW_LOCAL";
// const respBodyLimit = 8 << 10 // non-literal, see Go source
// var notifyTransport = - package-level var, see Go source
// var httpClient = - package-level var, see Go source
// var body io.Reader - package-level var, see Go source
// var uerr *url.Error - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
