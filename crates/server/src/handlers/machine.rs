//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/machine.rs`.
//! `server.experimental` machines: the machine-link pairing handshake (the
//! workerd version used a hibernating WebSocket — this one is a plain
//! POST action API backed by a persisted pairing registry) + the
//! integration well-known registry ops (handlers/integration lives outside
//! this snapshot; its ops are served here, from the Identity/Machines/
//! WellKnown node territory).
//!
//! Honesty note on the transport: the original route is also a raw
//! binary-frame link (workerd-machine-link.rs, Noise protocol frames over a
//! hibernating Durable Object socket). The GET + upgrade path below
//! completes the RFC 6455 handshake and serves the JSON status frames of
//! the pairing registry (hello / ping / link.status); the Noise-encrypted
//! binary link itself is NOT implemented — pairs use the HTTP actions.

#![allow(dead_code, unused_variables, unused_imports, non_snake_case)]

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::request_tracing::Trace;
use crate::AppState;
use std::io::BufReader;
use std::net::TcpStream;
use std::sync::{Arc, Mutex, OnceLock};

pub const MACHINE_GROUP_TAG: &str = "server.experimental";
/// The raw machine-link upgrade path (see workerd-machine-link.rs).
pub const MACHINE_LINK_PATH: &str = "/api/experimental/machine/link";
/// Handshake concurrency bound (Semaphore(MAX_HANDSHAKES)).
pub const MAX_HANDSHAKES: usize = 32;
/// A pending pairing code stays confirmable for this long (10 minutes);
/// expiry is enforced lazily on read, never by a background job.
pub const LINK_TTL_MS: f64 = 10.0 * 60.0 * 1000.0;
/// Pairing code length (6-8 chars per the wire contract; 8 here).
pub const LINK_CODE_LEN: usize = 8;
/// Unambiguous code alphabet: no 0/O/1/I/L (codes are read aloud and typed).
pub const LINK_CODE_ALPHABET: &[u8] = b"ABCDEFGHJKMNPQRSTUVWXYZ23456789";

// ---- the pairing registry ---------------------------------------------------

/// One device-pairing record: the code the desktop shows, the creation and
/// expiry timestamps, and (once confirmed) the confirming device.
#[derive(Debug, Clone)]
pub struct MachineLink {
    pub code: String,
    /// Creation time, epoch ms.
    pub created: f64,
    /// `created + LINK_TTL_MS`; a pending record past this is "expired".
    pub expires: f64,
    /// `"pending"` or `"confirmed"` (confirmed records stay until revoked;
    /// only pending records expire).
    pub status: &'static str,
    /// `{name, platform}` of the confirming device.
    pub device: Option<J>,
    pub confirmed_at: Option<f64>,
}

/// The pairing registry (OnceLock, loaded from links.json on first use).
static LINKS: OnceLock<Mutex<Vec<MachineLink>>> = OnceLock::new();

fn links() -> &'static Mutex<Vec<MachineLink>> {
    LINKS.get_or_init(|| Mutex::new(load_links()))
}

/// The pairing registry persists next to state.json/auth.json (the store's
/// resolved state dir), as `links.json`.
pub fn links_path() -> std::path::PathBuf {
    crate::store::Store::resolve_dir().join("links.json")
}

fn load_links() -> Vec<MachineLink> {
    load_links_from(&links_path())
}

fn load_links_from(path: &std::path::Path) -> Vec<MachineLink> {
    let Ok(txt) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    let Ok(v) = json::parse(&txt) else {
        return Vec::new();
    };
    v.get("links")
        .and_then(|x| x.as_arr())
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let code = row.get("code").and_then(|x| x.as_str())?.to_string();
                    let created = row.get("created").and_then(|x| x.as_f64()).unwrap_or(0.0);
                    let status = match row.get("status").and_then(|x| x.as_str()) {
                        Some("confirmed") => "confirmed",
                        _ => "pending",
                    };
                    Some(MachineLink {
                        expires: row
                            .get("expires")
                            .and_then(|x| x.as_f64())
                            .unwrap_or(created + LINK_TTL_MS),
                        device: row.get("device").cloned().filter(|d| !matches!(d, J::Null)),
                        confirmed_at: row
                            .get("confirmedAt")
                            .and_then(|x| x.as_f64())
                            .filter(|t| *t > 0.0),
                        code,
                        created,
                        status,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn save_links(list: &[MachineLink]) {
    let dir = crate::store::Store::resolve_dir();
    let _ = std::fs::create_dir_all(&dir);
    save_links_to(&links_path(), list);
}

fn save_links_to(path: &std::path::Path, list: &[MachineLink]) {
    let doc = json::o(vec![(
        "links",
        json::a(
            list.iter()
                .map(|l| {
                    json::o(vec![
                        ("code", json::s(&l.code)),
                        ("created", json::n(l.created)),
                        ("expires", json::n(l.expires)),
                        ("status", json::s(l.status)),
                        (
                            "device",
                            l.device.clone().unwrap_or(J::Null),
                        ),
                        (
                            "confirmedAt",
                            match l.confirmed_at {
                                Some(t) => json::n(t),
                                None => J::Null,
                            },
                        ),
                    ])
                })
                .collect(),
        ),
    )]);
    // tmp + rename, the same durability pattern store.rs uses for state.json
    let tmp = path.with_extension("json.tmp");
    if std::fs::write(&tmp, json::to_string(&doc)).is_ok() {
        let _ = std::fs::rename(&tmp, path);
    }
}

/// The lazy state machine: pending records past their TTL read as
/// "expired"; confirmed records stay confirmed until revoked.
pub fn link_state(link: &MachineLink, now: f64) -> &'static str {
    if link.status == "confirmed" {
        return "confirmed";
    }
    if now > link.expires {
        return "expired";
    }
    "pending"
}

/// An 8-char code from the unambiguous alphabet (xorshift entropy, the
/// same std-only source request-tracing uses).
pub fn generate_pairing_code() -> String {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as u64 ^ d.as_secs())
        .unwrap_or(0x9E3779B97F4A7C15)
        ^ (&generate_pairing_code as *const _ as u64);
    let mut x = seed | 1;
    let mut code = String::with_capacity(LINK_CODE_LEN);
    for _ in 0..LINK_CODE_LEN {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        code.push(LINK_CODE_ALPHABET[(x >> 33) as usize % LINK_CODE_ALPHABET.len()] as char);
    }
    code
}

fn link_public(link: &MachineLink, now: f64) -> J {
    let state = link_state(link, now);
    json::o(vec![
        ("code", json::s(&link.code)),
        ("status", json::s(state)),
        ("created", json::n(link.created)),
        ("expires", json::n(link.expires)),
        ("ttlMs", json::n(LINK_TTL_MS)),
        (
            "device",
            match (&link.device, state) {
                (Some(d), _) => d.clone(),
                _ => J::Null,
            },
        ),
        (
            "confirmedAt",
            match link.confirmed_at {
                Some(t) => json::n(t),
                None => J::Null,
            },
        ),
    ])
}

fn data_response(doc: J) -> Response {
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

fn link_not_found(code: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("MachineLinkNotFoundError")),
            ("message", json::s(format!("pairing code not found: {}", code))),
        ])),
    )
}

// ---- HTTP handler -----------------------------------------------------------

pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
    trace: &Trace,
) -> Response {
    match op {
        // ---- the machine-link pairing handshake (machine.link + the
        // experimental.machine.link alias): POST carries the action ----
        "machine.link" | "experimental.machine.link" => {
            if req.method == "GET" {
                // the original route is the raw ws upgrade; complete the
                // handshake and serve the JSON status frames of the pairing
                // registry (run_machine_link_socket below)
                if crate::api::ws::wants_upgrade(req) {
                    let key = req.header("sec-websocket-key").unwrap_or_default();
                    let mut resp =
                        crate::api::ws::handshake_response(&crate::api::ws::accept_key(&key));
                    resp.stream = "mlink";
                    return resp;
                }
                return Response::empty(426);
            }
            pairing_action(state, req)
        }
        // ---- integration ops (registry module outside the snapshot) ----
        "integration.list" => {
            let dir_ref = crate::location::request_ref(req);
            if let Err(resp) = crate::location::resolve(&dir_ref) {
                return resp;
            }
            let data = state.store.data.lock().unwrap();
            let items: Vec<J> = data
                .config
                .get("integration")
                .and_then(|v| v.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            drop(data);
            crate::location::response(&dir_ref.directory, J::Arr(items))
        }
        "integration.get" => {
            let dir_ref = crate::location::request_ref(req);
            if let Err(resp) = crate::location::resolve(&dir_ref) {
                return resp;
            }
            let integration_id = params
                .iter()
                .find(|(k, _)| k == "integrationID")
                .map(|(_, v)| v.clone())
                .unwrap_or_default();
            let data = state.store.data.lock().unwrap();
            let found = data
                .config
                .get("integration")
                .and_then(|v| v.as_arr())
                .and_then(|a| {
                    a.iter()
                        .find(|i| i.get("id").and_then(|v| v.as_str()) == Some(&integration_id))
                        .cloned()
                });
            drop(data);
            match found {
                Some(i) => crate::location::response(&dir_ref.directory, i),
                None => Response::json(
                    404,
                    json::to_string(&json::o(vec![
                        ("_tag", json::s("IntegrationNotFoundError")),
                        (
                            "message",
                            json::s(format!("Integration not found: {}", integration_id)),
                        ),
                    ])),
                ),
            }
        }
        "integration.wellknown.add" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let url = body
                .get("url")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if url.is_empty() || !(url.starts_with("http://") || url.starts_with("https://")) {
                return crate::middleware::schema_error::invalid_request(
                    "url is required",
                    Some("url"),
                );
            }
            let mut data = state.store.data.lock().unwrap();
            let mut list: Vec<J> = data
                .config
                .get("integration")
                .and_then(|v| v.as_arr())
                .map(|a| a.to_vec())
                .unwrap_or_default();
            list.push(json::o(vec![
                (
                    "id",
                    json::s(&format!("wlk_{}", crate::request_tracing::random_hex(8))),
                ),
                ("url", json::s(&url)),
                ("source", json::s("wellknown")),
            ]));
            data.config.set("integration", J::Arr(list));
            drop(data);
            state.store.save();
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}

// ---- the pairing actions -----------------------------------------------------

/// POST body dispatch: `{"action":"create"|"confirm"|"status"|"revoke", ...}`.
fn pairing_action(state: &Arc<AppState>, req: &Request) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let action = body
        .get("action")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    match action.as_str() {
        "create" => pairing_create(),
        "confirm" => pairing_confirm(&body),
        "status" => pairing_status(&body),
        "revoke" => pairing_revoke(&body),
        "" => crate::middleware::schema_error::invalid_request("action is required", Some("action")),
        other => crate::middleware::schema_error::invalid_request(
            &format!("unknown action: {other}"),
            Some("action"),
        ),
    }
}

/// `{"action":"create"}` -> a fresh 8-char code, pending for 10 minutes.
/// Expired pending records are pruned from the persisted list here (the
/// only place expiry rewrites state; reads enforce it lazily).
fn pairing_create() -> Response {
    let now = json::now_ms();
    let mut list = links().lock().unwrap().clone();
    list.retain(|l| link_state(l, now) != "expired");
    // codes are random; a collision only matters against live codes
    let code = loop {
        let candidate = generate_pairing_code();
        if !list.iter().any(|l| l.code == candidate) {
            break candidate;
        }
    };
    list.push(MachineLink {
        code: code.clone(),
        created: now,
        expires: now + LINK_TTL_MS,
        status: "pending",
        device: None,
        confirmed_at: None,
    });
    save_links(&list);
    *links().lock().unwrap() = list;
    data_response(json::o(vec![
        ("code", json::s(&code)),
        ("status", json::s("pending")),
        ("created", json::n(now)),
        ("expires", json::n(now + LINK_TTL_MS)),
        ("ttlMs", json::n(LINK_TTL_MS)),
        ("linkUrl", json::s(MACHINE_LINK_PATH)),
    ]))
}

/// `{"action":"confirm","code":...,"device":{name,platform}}` -> marks the
/// pending record confirmed. The code must exist and be unexpired.
fn pairing_confirm(body: &J) -> Response {
    let code = body
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    if code.is_empty() {
        return crate::middleware::schema_error::invalid_request("code is required", Some("code"));
    }
    let device = body.get("device").cloned();
    let device = match &device {
        Some(d @ J::Obj(_)) => Some(d.clone()),
        _ => None,
    };
    let now = json::now_ms();
    let mut list = links().lock().unwrap().clone();
    let Some(pos) = list.iter().position(|l| l.code == code) else {
        return link_not_found(&code);
    };
    let link = &mut list[pos];
    match link_state(link, now) {
        "expired" => {
            return Response::json(
                410,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("MachineLinkExpiredError")),
                    (
                        "message",
                        json::s(format!("pairing code {} expired", code)),
                    ),
                ])),
            );
        }
        "confirmed" => {
            return Response::json(
                409,
                json::to_string(&json::o(vec![
                    ("_tag", json::s("MachineLinkStateError")),
                    (
                        "message",
                        json::s(format!("pairing code {} already confirmed", code)),
                    ),
                ])),
            );
        }
        _ => {}
    }
    link.status = "confirmed";
    link.device = device;
    link.confirmed_at = Some(now);
    let doc = link_public(link, now);
    save_links(&list);
    *links().lock().unwrap() = list;
    data_response(doc)
}

/// `{"action":"status","code":...}` -> the lazy state read:
/// pending / confirmed / expired.
fn pairing_status(body: &J) -> Response {
    let code = body
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    if code.is_empty() {
        return crate::middleware::schema_error::invalid_request("code is required", Some("code"));
    }
    let now = json::now_ms();
    let list = links().lock().unwrap().clone();
    match list.iter().find(|l| l.code == code) {
        Some(link) => data_response(link_public(link, now)),
        None => link_not_found(&code),
    }
}

/// `{"action":"revoke","code":...}` -> removes the record (pending,
/// confirmed, or expired — revocation is unconditional).
fn pairing_revoke(body: &J) -> Response {
    let code = body
        .get("code")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_ascii_uppercase();
    if code.is_empty() {
        return crate::middleware::schema_error::invalid_request("code is required", Some("code"));
    }
    let mut list = links().lock().unwrap().clone();
    let before = list.len();
    list.retain(|l| l.code != code);
    if list.len() == before {
        return link_not_found(&code);
    }
    save_links(&list);
    *links().lock().unwrap() = list;
    data_response(json::o(vec![("code", json::s(&code)), ("revoked", json::b(true))]))
}

// ---- the ws status session ---------------------------------------------------

/// The GET + upgrade session: `link.hello` first, then client JSON frames —
/// `{"type":"ping"}` -> `pong`, `{"type":"link.status","code":...}` -> the
/// lazy pairing state, close ends the session. (The original binary
/// Noise-frame link is not implemented; see the module doc.)
pub fn run_machine_link_socket(writer: &mut TcpStream, state: &Arc<AppState>, req: &Request) {
    let hello = json::to_string(&json::o(vec![
        ("type", json::s("link.hello")),
        ("path", json::s(MACHINE_LINK_PATH)),
        ("ttlMs", json::n(LINK_TTL_MS)),
    ]));
    let _ = crate::api::ws::write_frame(
        writer,
        &crate::api::ws::Frame::Text(hello.into_bytes()),
    );
    let mut alive = true;
    // one buffered reader for the whole session: bytes a poll pulled into the
    // buffer but that belong to the next frame must survive the iteration
    let mut client = BufReader::new(writer.try_clone().expect("clone for mlink ws read"));
    while alive {
        match crate::api::ws::poll_client(&mut client, &mut alive) {
            Some(frame) => match frame {
                crate::api::ws::Frame::Text(data) => {
                    let text = String::from_utf8_lossy(&data).into_owned();
                    let frame = json::parse(&text).unwrap_or(J::Obj(vec![]));
                    let ftype = frame.get("type").and_then(|v| v.as_str()).unwrap_or("");
                    match ftype {
                        "ping" => {
                            let _ = crate::api::ws::write_frame(
                                writer,
                                &crate::api::ws::Frame::Text(
                                    json::to_string(&json::o(vec![("type", json::s("pong"))]))
                                        .into_bytes(),
                                ),
                            );
                        }
                        "link.status" => {
                            let code = frame
                                .get("code")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .trim()
                                .to_ascii_uppercase();
                            let now = json::now_ms();
                            let list = links().lock().unwrap().clone();
                            let doc = match list.iter().find(|l| l.code == code) {
                                Some(link) => link_public(link, now),
                                None => json::o(vec![
                                    ("code", json::s(&code)),
                                    ("status", json::s("unknown")),
                                ]),
                            };
                            let _ = crate::api::ws::write_frame(
                                writer,
                                &crate::api::ws::Frame::Text(
                                    json::to_string(&json::o(vec![
                                        ("type", json::s("link.state")),
                                        ("state", doc),
                                    ]))
                                    .into_bytes(),
                                ),
                            );
                        }
                        _ => {
                            let _ = crate::api::ws::write_frame(
                                writer,
                                &crate::api::ws::Frame::Text(
                                    json::to_string(&json::o(vec![
                                        ("type", json::s("error")),
                                        (
                                            "message",
                                            json::s(format!(
                                                "unknown frame type: {ftype}"
                                            )),
                                        ),
                                    ]))
                                    .into_bytes(),
                                ),
                            );
                        }
                    }
                }
                crate::api::ws::Frame::Ping(d) => {
                    let _ =
                        crate::api::ws::write_frame(writer, &crate::api::ws::Frame::Pong(d));
                }
                crate::api::ws::Frame::Close(_, _) => {
                    let _ = crate::api::ws::write_frame(
                        writer,
                        &crate::api::ws::Frame::Close(1000, String::new()),
                    );
                    alive = false;
                }
                _ => {}
            },
            None => {}
        }
        if !alive {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_codes_are_unambiguous_and_shaped() {
        for _ in 0..64 {
            let code = generate_pairing_code();
            assert_eq!(code.len(), LINK_CODE_LEN);
            for c in code.chars() {
                assert!(
                    LINK_CODE_ALPHABET.contains(&(c as u8)),
                    "code {} uses an ambiguous/foreign char",
                    code
                );
            }
        }
    }

    #[test]
    fn pairing_ttl_is_enforced_lazily() {
        let link = MachineLink {
            code: "TESTCODE".to_string(),
            created: 0.0,
            expires: LINK_TTL_MS,
            status: "pending",
            device: None,
            confirmed_at: None,
        };
        // inside the window: pending
        assert_eq!(link_state(&link, 1.0), "pending");
        assert_eq!(link_state(&link, LINK_TTL_MS), "pending");
        // one ms past the window: expired (no background job involved)
        assert_eq!(link_state(&link, LINK_TTL_MS + 1.0), "expired");
        // confirmed records do not expire
        let confirmed = MachineLink {
            status: "confirmed",
            device: None,
            confirmed_at: Some(5.0),
            ..link.clone()
        };
        assert_eq!(link_state(&confirmed, LINK_TTL_MS * 100.0), "confirmed");
    }

    #[test]
    fn pairing_links_roundtrip_through_links_json() {
        // the persisted list format (links.json) round-trips through a
        // throwaway temp file, not the real state dir
        let path = std::env::temp_dir().join(format!(
            "romacode-test-links-{}.json",
            std::process::id()
        ));
        let list = vec![
            MachineLink {
                code: "ABCD2345".to_string(),
                created: 100.0,
                expires: 100.0 + LINK_TTL_MS,
                status: "pending",
                device: None,
                confirmed_at: None,
            },
            MachineLink {
                code: "WXYZ6789".to_string(),
                created: 200.0,
                expires: 200.0 + LINK_TTL_MS,
                status: "confirmed",
                device: Some(json::o(vec![
                    ("name", json::s("pixel 9")),
                    ("platform", json::s("android")),
                ])),
                confirmed_at: Some(250.0),
            },
        ];
        save_links_to(&path, &list);
        let loaded = load_links_from(&path);
        let _ = std::fs::remove_file(&path);
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].code, "ABCD2345");
        assert_eq!(loaded[0].status, "pending");
        assert_eq!(loaded[1].code, "WXYZ6789");
        assert_eq!(loaded[1].status, "confirmed");
        assert_eq!(
            loaded[1]
                .device
                .as_ref()
                .and_then(|d| d.get("platform"))
                .and_then(|v| v.as_str()),
            Some("android")
        );
        assert_eq!(loaded[1].confirmed_at, Some(250.0));
    }
}
