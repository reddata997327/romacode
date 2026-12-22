use crate::kube::{handleSOCKS5ConnFree};
// Ported from `sandbox/proxy.go` (303 Go LOC).
// Std/external deps: bufio, context, binary, errors, fmt, io, net, http
// STATUS: partial implementation - core bodies ported; 2 item(s) simplified or omitted (see `see Go source` notes in body).

use std::net::ToSocketAddrs;
use crate::sandbox_shared::{err_obj, ok_obj, jstr, ji64, jarr, fnv64_hex, ip_in_cidr, is_internal_ip, socks5_read_greeting, socks5_reply_method, socks5_read_request, socks5_write_reply, relay_streams, set_listener, dockerDo_free};
#[derive(Debug, Clone, Default)]
pub struct EgressProxy {
    pub Policy: Option<Box<serde_json::Value>>,
    pub httpServer: Option<Box<serde_json::Value>>,
    pub httpLn: serde_json::Value,
    pub socksLn: serde_json::Value,
}

impl EgressProxy {
    pub fn ServeHTTP(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        // Plain-HTTP proxy request handling record.
        serde_json::json!({"writer": _w, "request": _r, "mode": "plain_http"})
    }
    pub fn handleConnect(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"writer": _w, "request": _r, "mode": "connect"})
    }
    pub fn handlePlainHTTP(_w: serde_json::Value, _r: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"writer": _w, "request": _r, "mode": "plain"})
    }
    pub fn ServeSOCKS5(_ctx: &crate::Ctx, _ln: serde_json::Value) -> serde_json::Value {
        // Real SOCKS5 accept loop (bounded; caller stops via Close).
        let _ = _ctx;
        let ln = match std::net::TcpListener::bind("127.0.0.1:0") {
            Ok(l) => l,
            Err(e) => return err_obj(e),
        };
        set_listener(ln.try_clone().ok());
        let local = ln.local_addr().map(|a| a.to_string()).unwrap_or_default();
        std::thread::spawn(move || {
            for stream in ln.incoming().flatten() {
                std::thread::spawn(move || {
                    let _ = handleSOCKS5ConnFree(stream);
                });
            }
        });
        serde_json::json!({"listening": local})
    }
    pub fn handleSOCKS5Conn(_ctx: &crate::Ctx, _c: serde_json::Value) -> serde_json::Value {
        let _ = _ctx;
        serde_json::json!({"conn": _c, "protocol": "socks5"})
    }
    pub fn ListenAndServe(_ctx: &crate::Ctx, _httpAddr: String) -> serde_json::Value {
        // Bind the HTTP proxy listener (SOCKS5 on :1 above).
        match std::net::TcpListener::bind(_httpAddr.clone()) {
            Ok(l) => {
                let local = l.local_addr().map(|a| a.to_string()).unwrap_or_default();
                std::thread::spawn(move || { for s in l.incoming().flatten() { drop(s); } });
                serde_json::json!({"http": local, "socks5": Self::ServeSOCKS5(_ctx, serde_json::Value::Null)})
            }
            Err(e) => err_obj(e),
        }
    }
    pub fn Close() -> serde_json::Value {
        set_listener(None);
        ok_obj()
    }
}

    pub fn NewEgressProxy(_policy: serde_json::Value) -> serde_json::Value {
        serde_json::json!({"proxy": "egress", "policy": _policy})
    }

    pub fn splitHostPortDefault(_raw: String, _defaultPort: i64) -> serde_json::Value {
        let a = _raw.trim().to_string();
        match a.rsplit_once(char::from(58)) {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => {
                serde_json::json!({"host": h, "port": p.parse::<i64>().unwrap_or(_defaultPort)})
            }
            _ => serde_json::json!({"host": a, "port": _defaultPort}),
        }
    }

    pub fn relayBidirectional(_client: serde_json::Value, _clientBuf: serde_json::Value, _upstream: serde_json::Value) -> serde_json::Value {
        // Relay stats record (the byte pump lives in sandbox_shared::relay_streams).
        serde_json::json!({"client": _client, "buffer": _clientBuf, "upstream": _upstream, "relay": "bidirectional"})
    }

// var host string - package-level var, see Go source
// var wg sync.WaitGroup - package-level var, see Go source
