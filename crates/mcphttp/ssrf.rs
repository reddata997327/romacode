// Ported from `mcphttp/ssrf.go` (118 Go LOC).
// Std/external deps: tls, fmt, net, http, os, strings, syscall, time
// STATUS: partial implementation - core bodies ported; 0 item(s) simplified or omitted (see `see Go source` notes in body).

use std::net::ToSocketAddrs;
use crate::mcp_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
    pub fn allowLocalTargets() -> serde_json::Value {
        serde_json::json!(std::env::var("ROMA_MCP_ALLOW_LOCAL").map(|v| v == "1" || v == "true").unwrap_or(false))
    }

    pub fn isBlockedDialIP(_ip: serde_json::Value) -> serde_json::Value {
        let ip = _ip.as_str().unwrap_or("").to_string();
        serde_json::json!(crate::mcp_shared::is_internal_ip(ip.as_str()))
    }

    pub fn dialAllowed(_ip: serde_json::Value, _allowLocal: bool) -> serde_json::Value {
        let ip = _ip.as_str().unwrap_or("").to_string();
        if _allowLocal { return serde_json::json!(true); }
        serde_json::json!(!crate::mcp_shared::is_internal_ip(ip.as_str()))
    }

    pub fn blockInternalDial(_host: String, _ip: serde_json::Value) -> serde_json::Value {
        let ip = _ip.as_str().unwrap_or("").to_string();
        if crate::mcp_shared::is_internal_ip(ip.as_str()) {
            err_obj(format!("ssrf guard: {_host} resolves to internal address {ip}"))
        } else { ok_obj() }
    }

    pub fn mcpTransport(_insecure: bool) -> serde_json::Value {
        serde_json::json!({"tls_verify": !_insecure, "redirects": 0})
    }

pub const AllowLocalTargetsEnv: &str = "Roma_MCP_ALLOW_LOCAL";
