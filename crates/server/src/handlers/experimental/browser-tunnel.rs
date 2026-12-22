//! Rust counterpart of the TypeScript module
//! `romacode/packages/server/src/handlers/experimental/browser-tunnel.rs`.
//! The binary browser-tunnel ws upgrade (BrowserTunnelGateway): a real
//! WebSocket tunnel over the same RFC 6455 machinery the persistent PTY
//! daemon uses (crate::api::ws). The tunnel client upgrades the connection;
//! the server says hello, then relays `http` request frames server-side
//! through the crate's own outbound client (crate::fetch::request_full —
//! curl subprocess for https, direct/proxy sockets for http) and answers
//! with response envelopes. This is the request plane only: the desktop
//! browser session itself (DOM, input) is out of scope here — the frames
//! below are the whole surface this route serves.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::collections::HashMap;
use std::io::BufReader;
use std::net::TcpStream;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

pub const BROWSER_TUNNEL_GROUP_TAG: &str = "server.experimental";

/// Live-tunnel bound: at most this many concurrent ws tunnel sessions.
pub const MAX_TUNNELS: usize = 10;
/// Per-request response cap: a relayed body larger than this is rejected
/// with an `http.error` frame instead of being framed back to the client.
/// The cap is enforced after the full response has been buffered by the
/// transport (fetch::request_full reads the complete body first).
pub const MAX_RESPONSE_BYTES: usize = 8 * 1024 * 1024;
/// Relay request bodies must decode to text (the curl transport sends them
/// through a config file, which is text-only); binary responses are fine —
/// they ride back base64-encoded.
pub const MAX_REQUEST_BODY_BYTES: usize = 8 * 1024 * 1024;
/// Outbound request timeout for one relayed `http` frame.
pub const REQUEST_TIMEOUT_SECS: u64 = 60;

// ---- the live-tunnel registry ----------------------------------------------

/// sid -> created (ms). A slot is claimed before the 101 is written and
/// released when the ws loop exits, so the count is the live-tunnel count.
static TUNNELS: OnceLock<Mutex<HashMap<String, f64>>> = OnceLock::new();

fn tunnels() -> &'static Mutex<HashMap<String, f64>> {
    TUNNELS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Claim one of the MAX_TUNNELS slots; None when the registry is full.
fn claim_tunnel_slot() -> Option<String> {
    let mut map = tunnels().lock().unwrap();
    if map.len() >= MAX_TUNNELS {
        return None;
    }
    let sid = json::id("tun");
    map.insert(sid.clone(), json::now_ms());
    Some(sid)
}

fn release_tunnel(sid: &str) {
    tunnels().lock().unwrap().remove(sid);
}

pub fn live_tunnels() -> usize {
    tunnels().lock().unwrap().len()
}

// ---- HTTP handler (the upgrade) --------------------------------------------

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        "browser.tunnel" => {
            // WS upgrade (mirrors persistentPty.attach): the 101 carries the
            // stream takeover kind, and the connection loop hands the raw
            // socket to run_tunnel_socket below, which claims the registry
            // slot (that claim is the authoritative cap check; this 503 is
            // the fast-fail before the handshake). Plain requests get 426.
            if crate::api::ws::wants_upgrade(req) {
                if live_tunnels() >= MAX_TUNNELS {
                    return Response::json(
                        503,
                        json::to_string(&json::o(vec![
                            ("_tag", json::s("ServiceUnavailableError")),
                            (
                                "message",
                                json::s(format!(
                                    "browser tunnel limit reached ({} live tunnels)",
                                    MAX_TUNNELS
                                )),
                            ),
                            ("service", json::s("browser-tunnel")),
                        ])),
                    );
                }
                let key = req.header("sec-websocket-key").unwrap_or_default();
                let mut resp =
                    crate::api::ws::handshake_response(&crate::api::ws::accept_key(&key));
                resp.stream = "tunnel";
                resp
            } else {
                Response::empty(426)
            }
        }
        _ => Response::empty(404),
    }
}

// ---- the ws tunnel session ---------------------------------------------------

/// The post-handshake tunnel loop: `tunnel.hello` first, then client JSON
/// frames (`http` -> relayed request + `http.response`, `ping` -> `pong`);
/// a close frame (or a dropped socket) releases the registry slot.
pub fn run_tunnel_socket(writer: &mut TcpStream, state: &Arc<AppState>, req: &Request) {
    let sid = match claim_tunnel_slot() {
        Some(sid) => sid,
        None => {
            // the upgrade's fast-fail check raced with another tunnel: the
            // authoritative cap lives here at claim time
            let _ = crate::api::ws::write_frame(
                writer,
                &crate::api::ws::Frame::Text(
                    json::to_string(&json::o(vec![
                        ("type", json::s("error")),
                        (
                            "message",
                            json::s(format!(
                                "browser tunnel limit reached ({} live tunnels)",
                                MAX_TUNNELS
                            )),
                        ),
                    ]))
                    .into_bytes(),
                ),
            );
            let _ = crate::api::ws::write_frame(
                writer,
                &crate::api::ws::Frame::Close(1013, "tunnel limit reached".to_string()),
            );
            return;
        }
    };
    eprintln!("[romacode] browser tunnel: {} attached (stream takeover)", sid);
    let hello = json::to_string(&json::o(vec![
        ("type", json::s("tunnel.hello")),
        ("sid", json::s(&sid)),
        (
            "limits",
            json::o(vec![
                ("maxResponseBytes", json::n(MAX_RESPONSE_BYTES as f64)),
                ("maxTunnels", json::n(MAX_TUNNELS as f64)),
            ]),
        ),
    ]));
    let _ = crate::api::ws::write_frame(
        writer,
        &crate::api::ws::Frame::Text(hello.into_bytes()),
    );
    let mut alive = true;
    // one buffered reader for the whole session: bytes a poll pulled into the
    // buffer but that belong to the next frame must survive the iteration
    let mut client = reader_of(writer);
    while alive {
        match crate::api::ws::poll_client(&mut client, &mut alive) {
            Some(frame) => match frame {
                crate::api::ws::Frame::Text(data) => {
                    handle_tunnel_frame(writer, state, &data);
                }
                crate::api::ws::Frame::Binary(data) => {
                    // binary frames are not part of the tunnel protocol
                    send_error(writer, None, "binary frames are not part of the tunnel protocol");
                }
                crate::api::ws::Frame::Ping(d) => {
                    let _ = crate::api::ws::write_frame(writer, &crate::api::ws::Frame::Pong(d));
                }
                crate::api::ws::Frame::Close(code, reason) => {
                    let _ = crate::api::ws::write_frame(
                        writer,
                        &crate::api::ws::Frame::Close(1000, String::new()),
                    );
                    alive = false;
                    let _ = (code, reason);
                }
                crate::api::ws::Frame::Pong(_) => {}
            },
            None => {}
        }
        if !alive {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    release_tunnel(&sid);
}

fn reader_of(writer: &mut TcpStream) -> BufReader<TcpStream> {
    BufReader::new(writer.try_clone().expect("clone for tunnel ws read"))
}

/// One client text frame -> one reply frame (or an `error` frame).
fn handle_tunnel_frame(writer: &mut TcpStream, state: &Arc<AppState>, data: &[u8]) {
    let text = String::from_utf8_lossy(data).into_owned();
    let frame = match json::parse(&text) {
        Ok(v) => v,
        Err(e) => return send_error(writer, None, &format!("invalid JSON frame: {e}")),
    };
    let ftype = frame.get("type").and_then(|v| v.as_str()).unwrap_or("");
    // optional client-chosen correlation id, echoed on every reply
    let req_id = frame.get("id").and_then(|v| v.as_str()).map(String::from);
    match ftype {
        "ping" => send_json(writer, &json::o(vec![("type", json::s("pong"))])),
        "http" => {
            let method = frame.get("method").and_then(|v| v.as_str()).unwrap_or("");
            let url = frame.get("url").and_then(|v| v.as_str()).unwrap_or("");
            let body_b64 = frame
                .get("body_b64")
                .and_then(|v| v.as_str())
                .map(String::from);
            match validate_http_frame(method, url, body_b64.as_deref()) {
                Ok((method, body)) => {
                    let headers: Vec<(String, String)> = relay_headers(&frame);
                    relay_http_frame(writer, &method, url, &headers, body.as_deref(), req_id.as_deref());
                }
                Err(e) => send_error(writer, req_id.as_deref(), &e),
            }
        }
        "" => send_error(writer, req_id.as_deref(), "frame is missing its type"),
        other => send_error(
            writer,
            req_id.as_deref(),
            &format!("unknown frame type: {other}"),
        ),
    }
}

/// Pure frame validation (also exercised by the unit tests): method must be
/// a known HTTP method, url must be http(s), the optional body must be valid
/// standard base64, UTF-8, and within the size cap. Returns the uppercased
/// method and the decoded body.
pub fn validate_http_frame(
    method: &str,
    url: &str,
    body_b64: Option<&str>,
) -> Result<(String, Option<String>), String> {
    let method = method.trim().to_ascii_uppercase();
    match method.as_str() {
        "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS" => {}
        "" => return Err("method is required".to_string()),
        other => return Err(format!("unsupported method: {other}")),
    }
    let url = url.trim();
    if url.is_empty() {
        return Err("url is required".to_string());
    }
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("only http:// and https:// URLs are tunneled".to_string());
    }
    let body = match body_b64 {
        None | Some("") => None,
        Some(b64) => {
            let decoded = crate::api::sha2::base64_decode(b64)
                .ok_or_else(|| "body_b64 is not valid base64".to_string())?;
            if decoded.len() > MAX_REQUEST_BODY_BYTES {
                return Err(format!(
                    "request body exceeds the {} MiB cap",
                    MAX_REQUEST_BODY_BYTES / (1024 * 1024)
                ));
            }
            let text = String::from_utf8(decoded)
                .map_err(|_| "request body must be UTF-8 text (the relay transport is text-based)".to_string())?;
            Some(text)
        }
    };
    Ok((method, body))
}

/// The client frame's `headers` object as wire pairs, with the headers the
/// relay itself must own (addressing, framing, connection management)
/// stripped: request_full writes host/content-length/connection itself, and
/// a client-supplied copy would corrupt the relayed request.
fn relay_headers(frame: &J) -> Vec<(String, String)> {
    const RELAY_OWNED: &[&str] = &[
        "host",
        "content-length",
        "connection",
        "transfer-encoding",
        "upgrade",
        "expect",
    ];
    frame
        .get("headers")
        .and_then(|v| v.as_obj())
        .map(|pairs| {
            pairs
                .iter()
                .filter(|(k, _)| !RELAY_OWNED.contains(&k.to_ascii_lowercase().as_str()))
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or_default().to_string()))
                .collect()
        })
        .unwrap_or_default()
}

/// Perform the relayed request server-side through the crate's own outbound
/// client and frame the response back.
fn relay_http_frame(
    writer: &mut TcpStream,
    method: &str,
    url: &str,
    headers: &[(String, String)],
    body: Option<&str>,
    req_id: Option<&str>,
) {
    let result = crate::fetch::request_full(
        method,
        url,
        headers,
        body,
        Duration::from_secs(REQUEST_TIMEOUT_SECS),
    );
    match result {
        Ok(resp) => {
            if resp.body.len() > MAX_RESPONSE_BYTES {
                send_error(
                    writer,
                    req_id,
                    &format!(
                        "response body exceeds the {} MiB cap",
                        MAX_RESPONSE_BYTES / (1024 * 1024)
                    ),
                );
                return;
            }
            // JSON objects cannot carry duplicate header names; later wire
            // occurrences win (the JSON.parse semantics the client sees)
            let mut header_obj: Vec<(String, J)> = Vec::new();
            for (k, v) in &resp.headers {
                match header_obj.iter_mut().find(|(hk, _)| hk == k) {
                    Some(existing) => existing.1 = json::s(v),
                    None => header_obj.push((k.clone(), json::s(v))),
                }
            }
            let mut reply = json::o(vec![
                ("type", json::s("http.response")),
                ("status", json::n(resp.status as f64)),
                ("headers", J::Obj(header_obj)),
                (
                    "body_b64",
                    json::s(&crate::api::sha2::base64(&resp.body)),
                ),
            ]);
            if let Some(id) = req_id {
                reply.set("id", json::s(id));
            }
            send_json(writer, &reply);
        }
        Err(e) => {
            let mut err = json::o(vec![
                ("type", json::s("http.error")),
                ("message", json::s(&e)),
            ]);
            if let Some(id) = req_id {
                err.set("id", json::s(id));
            }
            send_json(writer, &err);
        }
    }
}

fn send_json(writer: &mut TcpStream, doc: &J) {
    let _ = crate::api::ws::write_frame(
        writer,
        &crate::api::ws::Frame::Text(json::to_string(doc).into_bytes()),
    );
}

fn send_error(writer: &mut TcpStream, req_id: Option<&str>, message: &str) {
    let mut doc = json::o(vec![
        ("type", json::s("error")),
        ("message", json::s(message)),
    ]);
    if let Some(id) = req_id {
        doc.set("id", json::s(id));
    }
    send_json(writer, &doc);
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tunnel_validates_methods_and_schemes() {
        // happy path: method is normalized
        let (method, body) = validate_http_frame("get", "http://127.0.0.1:4096/api/info", None).unwrap();
        assert_eq!(method, "GET");
        assert!(body.is_none());
        // empty method / url
        assert!(validate_http_frame("", "http://x/", None).is_err());
        assert!(validate_http_frame("GET", "", None).is_err());
        // only http/https is tunneled
        assert!(validate_http_frame("GET", "ftp://example.com/", None).is_err());
        assert!(validate_http_frame("GET", "file:///etc/passwd", None).is_err());
        assert!(validate_http_frame("GET", "ws://example.com/", None).is_err());
        // unknown verbs are rejected before they reach the relay
        assert!(validate_http_frame("TRACE", "http://example.com/", None).is_err());
        assert!(validate_http_frame("CONNECT", "http://example.com/", None).is_err());
    }

    #[test]
    fn tunnel_validates_base64_bodies() {
        let b64 = crate::api::sha2::base64(b"{\"hello\":\"world\"}");
        let (method, body) =
            validate_http_frame("POST", "https://example.com/api", Some(&b64)).unwrap();
        assert_eq!(method, "POST");
        assert_eq!(body.as_deref(), Some("{\"hello\":\"world\"}"));
        // invalid base64
        assert!(validate_http_frame("POST", "http://example.com/", Some("!!!not-base64!!!")).is_err());
        // binary payloads are refused (the transport is text-based)
        let binary = crate::api::sha2::base64(&[0u8, 159, 146, 150]);
        assert!(validate_http_frame("POST", "http://example.com/", Some(&binary)).is_err());
        // oversized bodies are refused
        let big = vec![b'a'; MAX_REQUEST_BODY_BYTES + 1];
        let big_b64 = crate::api::sha2::base64(&big);
        assert!(validate_http_frame("POST", "http://example.com/", Some(&big_b64)).is_err());
    }

    #[test]
    fn tunnel_registry_bounds_live_slots() {
        // the registry counts live tunnels and enforces the cap
        let mut claimed = Vec::new();
        for _ in 0..MAX_TUNNELS {
            match claim_tunnel_slot() {
                Some(sid) => claimed.push(sid),
                None => panic!("registry refused a slot below the cap"),
            }
        }
        assert_eq!(live_tunnels(), MAX_TUNNELS);
        assert!(claim_tunnel_slot().is_none(), "cap not enforced");
        for sid in &claimed {
            release_tunnel(sid);
        }
        assert_eq!(live_tunnels(), 0);
    }
}
