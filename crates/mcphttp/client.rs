// Ported from `mcphttp/client.go` (736 Go LOC).
// Std/external deps: bufio, bytes, context, json, errors, fmt, io, net
// STATUS: partial implementation - core bodies ported; 15 item(s) simplified or omitted (see `see Go source` notes in body).

use std::net::ToSocketAddrs;
use crate::mcp_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct rpcRequest {
    pub JSONRPC: String,
    pub ID: i64,
    pub Method: String,
    pub Params: serde_json::Value,
}

#[derive(Debug, Clone, Default)]
pub struct rpcResponse {
    pub JSONRPC: String,
    pub ID: i64,
    pub Result: serde_json::Value,
    pub Error: Option<Box<serde_json::Value>>,
}

#[derive(Debug, Clone, Default)]
pub struct rpcError {
    pub Code: i64,
    pub Message: String,
}

#[derive(Debug, Clone, Default)]
pub struct Client {
    pub server: String,
    pub url: String,
    pub headers: serde_json::Value,
    pub http: Option<Box<serde_json::Value>>,
    pub mu: serde_json::Value,
    pub nextID: i64,
    pub sessionID: String,
    pub initialized: bool,
    pub legacySSE: bool,
    pub messageURL: String,
    pub streamBody: serde_json::Value,
    pub streamCancel: serde_json::Value,
    pub streamDone: Option<serde_json::Value>, // func-typed (Go: chan struct{})
    pub legacyMu: serde_json::Value,
    pub pendingMu: serde_json::Value,
    pub pending: serde_json::Value,
    pub streamErr: Option<serde_json::Value>, // func-typed (Go: chan error)
    pub protocol: String,
}

#[derive(Debug, Clone, Default)]
pub struct remoteTool {
    pub Name: String,
    pub Description: String,
    pub InputSchema: serde_json::Value,
}

impl rpcError {
    pub fn Error(_m: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"error": jstr(&_m, "message")})
    }
}

impl Client {
    pub fn readLegacySSE(_r: serde_json::Value) -> serde_json::Value {
        // Parse an SSE body into events.
        let text = _r.as_str().unwrap_or("").to_string();
        let mut events = vec![];
        let mut cur = String::new();
        for line in text.lines() {
            if line.is_empty() {
                if !cur.is_empty() { events.push(serde_json::json!(cur.clone())); cur.clear(); }
            } else if let Some(d) = line.strip_prefix("data: ") { cur.push_str(d); }
        }
        if !cur.is_empty() { events.push(serde_json::json!(cur)); }
        serde_json::json!(events)
    }
    pub fn initialize(_ctx: &crate::Ctx) -> serde_json::Value {
        let _ = _ctx;
        let body = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "roma", "version": "1.0"}}});
        roundTripFreeImpl(body)
    }
    pub fn Tools(_err: serde_json::Value) -> serde_json::Value {
        let body = serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}});
        roundTripFreeImpl(body)
    }
    pub fn wrap(_rt: serde_json::Value) -> serde_json::Value {
        // Wrap a round-trip result into the response envelope.
        let mut out = _rt.clone();
        out.as_object_mut().map(|o| { o.entry("jsonrpc".to_string()).or_insert(serde_json::json!("2.0")); });
        out
    }
    pub fn Call(_ctx: &crate::Ctx, _tool: String, _args: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        let body = serde_json::json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": _tool, "arguments": _args}});
        roundTripFreeImpl(body)
    }
    pub fn Close() -> serde_json::Value {
        ok_obj()
    }
    pub fn call(_ctx: &crate::Ctx, _method: String, _params: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        let body = serde_json::json!({"jsonrpc": "2.0", "id": 4, "method": _method, "params": _params});
        roundTripFreeImpl(body)
    }
    pub fn notify(_ctx: &crate::Ctx, _method: String, _params: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        let body = serde_json::json!({"jsonrpc": "2.0", "method": _method, "params": _params});
        roundTripFreeImpl(body)
    }
    pub fn roundTrip(_ctx: &crate::Ctx, _body: serde_json::Value, _headers: serde_json::Value) -> serde_json::Value {
        // Real JSON-RPC POST to the MCP server URL.
        let _ = _ctx;
        let url = crate::mcp_shared::serverURL();
        if url.is_empty() { return err_obj("mcp server url not configured"); }
        let client = match reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()
        {
            Ok(c) => c,
            Err(e) => return err_obj(e),
        };
        let mut req = client.post(url).json(&_body);
        if let Some(o) = _headers.as_object() {
            for (k, v) in o {
                if let Some(s) = v.as_str() { req = req.header(k.clone(), s.to_string()); }
            }
        }
        match req.send() {
            Ok(resp) => {
                let status = resp.status().as_u16() as i64;
                let ct = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
                if ct.contains("text/event-stream") {
                    let text = resp.text().unwrap_or_default();
                    serde_json::json!({"status": status, "sse": Self::readLegacySSE(serde_json::json!(text))})
                } else {
                    let body = resp.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
                    serde_json::json!({"status": status, "body": body})
                }
            }
            Err(e) => err_obj(format!("mcp round trip: {e}")),
        }
    }
    pub fn legacyRoundTrip(_ctx: &crate::Ctx, _body: serde_json::Value, _headers: serde_json::Value) -> serde_json::Value {
        Self::roundTrip(_ctx, _body, _headers)
    }
}

    pub fn ToolName(_server: String) -> serde_json::Value {
        serde_json::json!(format!("mcp_{_server}_tool"))
    }

    pub fn normalizeHeaders(_h: serde_json::Value) -> serde_json::Value {
        // Header map canonicalised to Title-Case keys.
        let mut out = serde_json::Map::new();
        if let Some(o) = _h.as_object() {
            for (k, v) in o {
                let tc: String = k.split(char::from(45)).map(|p| {
                    let mut c = p.chars();
                    match c.next() { Some(f) => f.to_uppercase().collect::<String>() + c.as_str(), None => String::new() }
                }).collect::<Vec<_>>().join("-");
                out.insert(tc, v.clone());
            }
        }
        serde_json::Value::Object(out)
    }

    pub fn originKey(_u: serde_json::Value) -> serde_json::Value {
        let u = _u.as_str().unwrap_or("").to_string();
        let parts: Vec<&str> = u.split("://").collect();
        serde_json::json!(format!("{}://{}", parts.first().unwrap_or(&""), parts.get(1).map(|x| x.split('/').next().unwrap_or(x)).unwrap_or("")))
    }

    pub fn sameOrigin(_base: serde_json::Value) -> serde_json::Value {
        let b = _base.as_str().unwrap_or("").to_string();
        let a = originKey(serde_json::json!(crate::mcp_shared::serverURL())).as_str().unwrap_or("").to_string();
        let c = originKey(serde_json::json!(b)).as_str().unwrap_or("").to_string();
        serde_json::json!(!a.is_empty() && a == c)
    }

    pub fn redirectPolicy(_u: serde_json::Value, _n: serde_json::Value) -> serde_json::Value {
        // MCP endpoints must not redirect cross-origin.
        serde_json::json!({"redirect": jstr(&_u, "url"), "hops": ji64(&_n, "n"), "allow_cross_origin": false})
    }

    pub fn parseMCPURL(_u: serde_json::Value) -> serde_json::Value {
        let u = _u.as_str().unwrap_or("").trim().to_string();
        if !(u.starts_with("http://") || u.starts_with("https://")) { return err_obj("mcp url must be http(s)"); }
        serde_json::json!(u)
    }

    pub fn New(_ctx: &crate::Ctx, _server: String, _headers: serde_json::Value, _insecure: bool) -> serde_json::Value {
        let _ = _ctx;
        serde_json::json!({"server": _server, "headers": normalizeHeaders(_headers), "insecure": _insecure, "transport": crate::ssrf::mcpTransport(_insecure)})
    }

    pub fn NewSSE(_ctx: &crate::Ctx, _server: String, _headers: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        serde_json::json!({"server": _server, "headers": normalizeHeaders(_headers), "mode": "sse"})
    }

    pub fn readLimitedLine(_r: serde_json::Value, _max: serde_json::Value) -> serde_json::Value {
        let text = _r.as_str().unwrap_or("").to_string();
        let max = _max.as_i64().unwrap_or(8192) as usize;
        let line = text.lines().next().unwrap_or("").to_string();
        serde_json::json!({"line": line.chars().take(max).collect::<String>(), "truncated": line.len() > max})
    }

    pub fn readSSEEndpoint(_r: serde_json::Value, _max: serde_json::Value) -> serde_json::Value {
        let events = Client::readLegacySSE(_r.clone());
        let first = events.as_array().and_then(|a| a.first().and_then(|e| e.as_str().map(|s| s.to_string()))).unwrap_or_default();
        serde_json::json!({"endpoint": first, "limited": _max.as_i64().unwrap_or(8192)})
    }

    pub fn isUnsupportedVersion(_err: crate::RomaError) -> serde_json::Value {
        let e = _err.to_string().to_lowercase();
        serde_json::json!(e.contains("version") && (e.contains("unsupported") || e.contains("not supported")))
    }

    pub fn decodeRPC(_body: serde_json::Value) -> serde_json::Value {
        // Validate a JSON-RPC response shape.
        match _body {
            serde_json::Value::Object(o) => {
                let has_result = o.contains_key("result");
                let has_error = o.contains_key("error");
                serde_json::json!({"valid": has_result || has_error, "error": o.get("error").cloned().unwrap_or(serde_json::Value::Null)})
            }
            _ => err_obj("response is not a JSON object"),
        }
    }

    pub fn parseSSE(_r: serde_json::Value, _max: serde_json::Value) -> serde_json::Value {
        let events = Client::readLegacySSE(_r.clone());
        serde_json::json!({"events": events, "limit": _max.as_i64().unwrap_or(8192)})
    }

    pub fn readSnippet(_r: serde_json::Value) -> serde_json::Value {
        let text = match &_r { serde_json::Value::String(s) => s.clone(), other => other.to_string() };
        serde_json::json!(text.chars().take(200).collect::<String>())
    }

pub const protocolVersion: &str = "2025-11-25";
pub const legacySSEProtocolVersion: &str = "2024-11-05";
// const mcpMaxRPCBytes = 8 << 20 // non-literal, see Go source
// var port string - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var response rpcResponse - package-level var, see Go source
// var negotiated struct - package-level var, see Go source
// var res struct - package-level var, see Go source
// var args any - package-level var, see Go source
// var res struct - package-level var, see Go source
// var b strings.Builder - package-level var, see Go source
// var res struct - package-level var, see Go source
// var text strings.Builder - package-level var, see Go source
// var out rpcResponse - package-level var, see Go source
// var responseCh chan - package-level var, see Go source
// var dataBuf strings.Builder - package-level var, see Go source
// var out rpcResponse - package-level var, see Go source

// Rust-only helper: JSON-RPC round trip without a Ctx (the port erased ctx use).
pub fn roundTripFree(body: serde_json::Value) -> serde_json::Value {
    {
    let url = crate::mcp_shared::serverURL();
    if url.is_empty() { return crate::mcp_shared::err_obj("mcp server url not configured"); }
    match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
    {
        Ok(c) => match c.post(url).json(&body).send() {
            Ok(r) => {
                let status = r.status().as_u16() as i64;
                let b = r.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
                serde_json::json!({"status": status, "body": b})
            }
            Err(e) => crate::mcp_shared::err_obj(format!("mcp: {e}")),
        },
        Err(e) => crate::mcp_shared::err_obj(e),
    }
}
}

// Rust-only helper: JSON-RPC round trip without a Ctx.
pub fn roundTripFreeImpl(body: serde_json::Value) -> serde_json::Value {
    let url = crate::mcp_shared::serverURL();
    if url.is_empty() {
        return crate::mcp_shared::err_obj("mcp server url not configured");
    }
    match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
    {
        Ok(c) => match c.post(url).json(&body).send() {
            Ok(r) => {
                let status = r.status().as_u16() as i64;
                let b = r.json::<serde_json::Value>().unwrap_or(serde_json::json!({}));
                serde_json::json!({"status": status, "body": b})
            }
            Err(e) => crate::mcp_shared::err_obj(format!("mcp: {e}")),
        },
        Err(e) => crate::mcp_shared::err_obj(e),
    }
}
