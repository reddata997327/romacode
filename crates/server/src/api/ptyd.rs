//! The persistent PTY daemon: sessions survive client disconnects, attach
//! and detach freely, replay their scrollback, and stream over WebSocket
//! framing. Each session owns a real kernel PTY — `/dev/ptmx` master plus a
//! `setsid`-ed child with the slave as its controlling terminal — allocated
//! through `extern "C"` ioctl calls (the server stays dependency-free).
//!
//! Lifecycle: `POST /api/pty` spawns and returns immediately; a reader
//! thread pumps master output into a capped scrollback ring and every
//! attached reader's channel; a disconnect removes only that reader — the
//! child keeps running; re-attach replays from any offset.
//!
//! The kernel PTY allocation is the one place in the server that needs
//! `unsafe` (extern C ioctls against /dev/ptmx); the module-level allow is
//! deliberate and scoped to exactly those calls.

#![allow(dead_code)]
#![allow(unsafe_code)]

use std::collections::HashMap;
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::os::unix::process::CommandExt;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::AppState;

// ---- libc constants (linux x86_64/aarch64) --------------------------------

const TIOCGPTN: u64 = 0x80045430;
const TIOCSPTLCK: u64 = 0x40045431;
const TIOCSCTTY: u64 = 0x540E;
const TIOCSWINSZ: u64 = 0x5414;
const SIGKILL: i32 = 9;
const SIGTERM: i32 = 15;

extern "C" {
    fn ioctl(fd: i32, request: u64, ...) -> i32;
    fn dup2(oldfd: i32, newfd: i32) -> i32;
    fn setsid() -> i32;
    #[link_name = "kill"]
    fn sys_kill(pid: i32, sig: i32) -> i32;
}

pub const SCROLLBACK_CAP: usize = 256 * 1024;

/// One persistent PTY session: the kernel pty pair, the child, the capped
/// scrollback, and the attached readers. Lock discipline: the registry
/// mutex is only taken for a single map operation (never across another
/// lock), per-session state uses short guards, and the attached-reader
/// count is an atomic — no nested lock ordering, no deadlocks.
pub struct PtySession {
    pub id: String,
    pub command: String,
    pub cwd: String,
    pub created: f64,
    /// total bytes ever produced (the scrollback's tail is `(total, buf)`).
    total: AtomicU64,
    scrollback: Mutex<Vec<u8>>,
    /// writer half of the master (the reader half lives in the pump thread).
    master_write: Mutex<Option<std::fs::File>>,
    pub pid: Mutex<u32>,
    pub exit_code: Mutex<Option<i32>>,
    alive: AtomicBool,
    readers: Mutex<Vec<(String, std::sync::mpsc::Sender<Vec<u8>>)>>,
    /// attached readers, readable without taking any lock.
    attached: AtomicU64,
    next_reader: AtomicU64,
}

impl PtySession {
    fn push_scrollback(&self, bytes: &[u8]) {
        let mut buf = self.scrollback.lock().unwrap();
        buf.extend_from_slice(bytes);
        if buf.len() > SCROLLBACK_CAP {
            let drop = buf.len() - SCROLLBACK_CAP;
            buf.drain(0..drop);
        }
        self.total.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    }

    /// `(bytes, next_offset)` — the scrollback from a byte offset.
    fn replay_from(&self, offset: u64) -> (Vec<u8>, u64) {
        let buf = self.scrollback.lock().unwrap();
        let total = self.total.load(Ordering::Relaxed);
        let buf_start = total - buf.len() as u64;
        let from = offset.max(buf_start);
        let start = (from - buf_start) as usize;
        (buf[start.min(buf.len())..].to_vec(), total)
    }

    pub fn doc(&self) -> J {
        json::o(vec![
            ("id", json::s(&self.id)),
            ("command", json::s(&self.command)),
            ("cwd", json::s(&self.cwd)),
            ("created", json::n(self.created)),
            ("pid", json::n(*self.pid.lock().unwrap() as f64)),
            (
                "exit",
                match &*self.exit_code.lock().unwrap() {
                    Some(c) => json::n(*c as f64),
                    None => J::Null,
                },
            ),
            ("alive", json::b(self.alive.load(Ordering::Relaxed))),
            ("bytes", json::n(self.total.load(Ordering::Relaxed) as f64)),
            ("attached", json::n(self.attached.load(Ordering::Relaxed) as f64)),
            ("persistent", json::b(true)),
        ])
    }
}

/// The daemon registry (lives in `AppState`; sessions outlive connections).
#[derive(Default)]
pub struct PtyRegistry {
    sessions: HashMap<String, Arc<PtySession>>,
}

impl PtyRegistry {
    pub fn get(&self, id: &str) -> Option<Arc<PtySession>> {
        self.sessions.get(id).cloned()
    }
    pub fn list(&self) -> Vec<Arc<PtySession>> {
        let mut v: Vec<Arc<PtySession>> = self.sessions.values().cloned().collect();
        v.sort_by(|a, b| a.created.partial_cmp(&b.created).unwrap_or(std::cmp::Ordering::Equal));
        v
    }
    fn insert(&mut self, session: Arc<PtySession>) {
        self.sessions.insert(session.id.clone(), session);
    }
    fn remove(&mut self, id: &str) {
        self.sessions.remove(id);
    }
}

fn pty_unavailable() -> Response {
    Response::json(
        503,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ServiceUnavailableError")),
            ("message", json::s("kernel pty unavailable on this host")),
        ])),
    )
}

/// Spawn a persistent PTY session: real kernel pty, child in its own
/// session with the slave as controlling terminal.
pub fn spawn(
    state: &Arc<AppState>,
    command: &str,
    cwd: &str,
    cols: u16,
    rows: u16,
) -> Result<Arc<PtySession>, Response> {
    let master = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/ptmx")
        .map_err(|_| pty_unavailable())?;
    let fd = master.as_raw_fd();
    let mut ptn: i32 = -1;
    let rc = unsafe { ioctl(fd, TIOCGPTN, &mut ptn as *mut i32) };
    if rc != 0 || ptn < 0 {
        return Err(pty_unavailable());
    }
    let lock: i32 = 0;
    unsafe { ioctl(fd, TIOCSPTLCK, &lock as *const i32) };
    let slave_path = format!("/dev/pts/{}", ptn);
    let master_read = master.try_clone().map_err(|_| pty_unavailable())?;
    let master_write = master;

    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let mut cmd = std::process::Command::new(shell);
    cmd.arg("-c")
        .arg(command)
        .current_dir(if cwd.is_empty() { "." } else { cwd })
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .env("TERM", "xterm-256color");
    // the child becomes a session leader with the slave as its controlling
    // terminal (the pre_exec hook runs between fork and exec)
    unsafe {
        cmd.pre_exec(move || {
            let slave = std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&slave_path)?;
            setsid();
            ioctl(slave.as_raw_fd(), TIOCSCTTY, 0u64);
            let sfd = slave.as_raw_fd();
            dup2(sfd, 0);
            dup2(sfd, 1);
            dup2(sfd, 2);
            // apply the requested window size on the slave (rows, cols, 0, 0)
            let ws = [rows.to_ne_bytes(), cols.to_ne_bytes(), [0u8; 2], [0u8; 2]].concat();
            ioctl(sfd, TIOCSWINSZ, ws.as_ptr());
            Ok(())
        });
    }
    let child = cmd.spawn();
    let child = child.map_err(|e| {
        Response::json(
            500,
            json::to_string(&json::o(vec![
                ("_tag", json::s("SpawnError")),
                ("message", json::s(format!("pty child failed: {}", e))),
            ])),
        )
    })?;
    let pid = child.id();

    let session = Arc::new(PtySession {
        id: json::id("pty"),
        command: command.to_string(),
        cwd: cwd.to_string(),
        created: json::now_ms(),
        total: AtomicU64::new(0),
        scrollback: Mutex::new(Vec::new()),
        master_write: Mutex::new(Some(master_write)),
        pid: Mutex::new(pid),
        exit_code: Mutex::new(None),
        alive: AtomicBool::new(true),
        readers: Mutex::new(Vec::new()),
        attached: AtomicU64::new(0),
        next_reader: AtomicU64::new(1),
    });
    let sid = session.id.clone();
    state.ptys.lock().unwrap().insert(session.clone());

    // the reaper thread owns the child handle: it records the exit code on
    // the session (the child belongs to the daemon, not to any request)
    let reap_session = session.clone();
    std::thread::Builder::new()
        .name(format!("pty-reap-{}", pid))
        .spawn(move || {
            let mut child = child;
            loop {
                match child.try_wait() {
                    Ok(Some(status)) => {
                        *reap_session.exit_code.lock().unwrap() = Some(status.code().unwrap_or(-1));
                        reap_session.alive.store(false, Ordering::Relaxed);
                        return;
                    }
                    Ok(None) => std::thread::sleep(Duration::from_millis(200)),
                    Err(_) => {
                        reap_session.alive.store(false, Ordering::Relaxed);
                        return;
                    }
                }
            }
        })
        .ok();

    // the pump thread: master -> scrollback + every attached reader; marks
    // the session dead on EOF/EIO (the session stays listed for replay)
    let pump_state = Arc::clone(state);
    std::thread::Builder::new()
        .name(format!("pty-pump-{}", sid))
        .spawn(move || {
            let mut master = master_read;
            let mut buf = [0u8; 4096];
            loop {
                match master.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        // short guard: registry for one statement, then the
                        // session's own locks (never nested with the registry)
                        let session = pump_state.ptys.lock().unwrap().get(&sid);
                        if let Some(s) = session {
                            s.push_scrollback(&buf[..n]);
                            let mut readers = s.readers.lock().unwrap();
                            let before = readers.len();
                            readers.retain(|(_, tx)| tx.send(buf[..n].to_vec()).is_ok());
                            let dead = before - readers.len();
                            drop(readers);
                            if dead > 0 {
                                s.attached.fetch_sub(dead as u64, Ordering::Relaxed);
                            }
                        }
                    }
                }
            }
            if let Some(s) = pump_state.ptys.lock().unwrap().get(&sid) {
                s.alive.store(false, Ordering::Relaxed);
            }
        })
        .ok();
    Ok(session)
}

// ---- registry-facing operations (used by ws.rs and the handlers) ----------

/// Attach a reader: returns `(reader id, receiver)` — the receiver is held
/// by the attached client (None when the session is gone).
pub fn attach(
    state: &Arc<AppState>,
    pty_id: &str,
    _from_offset: u64,
) -> Option<(String, std::sync::mpsc::Receiver<Vec<u8>>)> {
    // short guards: the registry lock lives for one statement, never across
    // the readers lock (the pump takes them in the same one-at-a-time order)
    let session = state.ptys.lock().unwrap().get(pty_id)?;
    let id = format!("rdr-{}", session.next_reader.fetch_add(1, Ordering::Relaxed));
    let (tx, rx) = std::sync::mpsc::channel::<Vec<u8>>();
    session.readers.lock().unwrap().push((id.clone(), tx));
    session.attached.fetch_add(1, Ordering::Relaxed);
    Some((id, rx))
}

/// Detach a reader: the channel drops, the session keeps running.
pub fn detach(state: &Arc<AppState>, pty_id: &str, reader_id: &str) -> bool {
    let session = match state.ptys.lock().unwrap().get(pty_id) {
        Some(s) => s,
        None => return false,
    };
    let removed = {
        let mut readers = session.readers.lock().unwrap();
        let before = readers.len();
        readers.retain(|(id, _)| id != reader_id);
        before - readers.len()
    };
    if removed > 0 {
        session
            .attached
            .fetch_sub(removed.min(1) as u64, Ordering::Relaxed);
        true
    } else {
        false
    }
}

/// Scrollback replay from an offset: `(bytes, next_offset)`.
pub fn replay(state: &Arc<AppState>, pty_id: &str, from_offset: u64) -> (Vec<u8>, u64) {
    match state.ptys.lock().unwrap().get(pty_id) {
        Some(session) => session.replay_from(from_offset),
        None => (vec![], 0),
    }
}

/// Write to the PTY master (the child's stdin).
pub fn write_input(state: &Arc<AppState>, pty_id: &str, data: &[u8]) -> Result<usize, String> {
    let session = state
        .ptys
        .lock()
        .unwrap()
        .get(pty_id)
        .ok_or_else(|| format!("pty not found: {}", pty_id))?;
    let mut guard = session.master_write.lock().unwrap();
    let file = guard.as_mut().ok_or_else(|| "pty closed".to_string())?;
    file.write_all(data)
        .map(|_| data.len())
        .map_err(|e| e.to_string())
}

/// Resize the pty window (TIOCSWINSZ on the master).
pub fn resize(state: &Arc<AppState>, pty_id: &str, cols: u16, rows: u16) -> bool {
    let session = match state.ptys.lock().unwrap().get(pty_id) {
        Some(s) => s,
        None => return false,
    };
    let guard = session.master_write.lock().unwrap();
    if let Some(file) = guard.as_ref() {
        let ws = [
            cols.to_ne_bytes(),
            rows.to_ne_bytes(),
            [0u8; 2],
            [0u8; 2],
        ]
        .concat();
        unsafe { ioctl(file.as_raw_fd(), TIOCSWINSZ, ws.as_ptr()) };
        true
    } else {
        false
    }
}

/// Kill the session's child (SIGTERM then SIGKILL); the scrollback survives.
pub fn kill(state: &Arc<AppState>, pty_id: &str) -> bool {
    let session = match state.ptys.lock().unwrap().get(pty_id) {
        Some(s) => s,
        None => return false,
    };
    let pid = *session.pid.lock().unwrap() as i32;
    unsafe {
        sys_kill(pid, SIGTERM);
        std::thread::sleep(Duration::from_millis(50));
        sys_kill(pid, SIGKILL);
    }
    session.alive.store(false, Ordering::Relaxed);
    true
}

// ---- HTTP handlers ---------------------------------------------------------

fn not_found(pty_id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("PtyNotFoundError")),
            ("message", json::s(format!("pty not found: {}", pty_id))),
        ])),
    )
}

fn param_of(params: &[(String, String)], key: &str) -> String {
    params
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.clone())
        .unwrap_or_default()
}

/// `pty.*` (the /api/pty group) + `persistentPty.*` (the experimental
/// persistent daemon group) — one implementation behind both prefixes.
pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
) -> Response {
    let pty_id = param_of(params, "ptyID");
    match op {
        "pty.list" => {
            // collect Arcs under one short registry guard, build docs without
            // holding it (doc() needs no registry any more)
            let sessions = state.ptys.lock().unwrap().list();
            let mut docs: Vec<J> = sessions.iter().map(|s| s.doc()).collect();
            docs.reverse();
            data_response(json::o(vec![("ptys", J::Arr(docs))]))
        }
        "pty.create" | "persistentPty.create" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let command = body
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or("env; echo pty-ready");
            let cwd = body
                .get("cwd")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            let cols = body.get("cols").and_then(|v| v.as_f64()).unwrap_or(80.0) as u16;
            let rows = body.get("rows").and_then(|v| v.as_f64()).unwrap_or(24.0) as u16;
            match spawn(state, command, &cwd, cols, rows) {
                Ok(session) => data_response(session.doc()),
                Err(resp) => resp,
            }
        }
        "pty.get" | "persistentPty.get" => match state.ptys.lock().unwrap().get(&pty_id) {
            Some(s) => data_response(s.doc()),
            None => not_found(&pty_id),
        },
        "pty.update" | "persistentPty.resize" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let cols = body.get("cols").and_then(|v| v.as_f64()).unwrap_or(80.0) as u16;
            let rows = body.get("rows").and_then(|v| v.as_f64()).unwrap_or(24.0) as u16;
            if resize(state, &pty_id, cols, rows) {
                Response::empty(204)
            } else {
                not_found(&pty_id)
            }
        }
        "pty.remove" | "persistentPty.kill" => {
            if kill(state, &pty_id) {
                Response::empty(204)
            } else {
                not_found(&pty_id)
            }
        }
        "persistentPty.output" | "persistentPty.replay" => {
            let from = req
                .query
                .get("offset")
                .or_else(|| req.query.get("replayFrom"))
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            if state.ptys.lock().unwrap().get(&pty_id).is_none() {
                return not_found(&pty_id);
            }
            let (bytes, next) = replay(state, &pty_id, from);
            let mut doc = json::o(vec![
                ("offset", json::n(from as f64)),
                ("nextOffset", json::n(next as f64)),
                ("output", json::s(&String::from_utf8_lossy(&bytes))),
            ]);
            doc.set("persistent", json::b(true));
            data_response(doc)
        }
        "persistentPty.write" => {
            let body = &req.body;
            match write_input(state, &pty_id, body) {
                Ok(n) => data_response(json::o(vec![("written", json::n(n as f64))])),
                Err(e) => not_found(&e),
            }
        }
        "persistentPty.detach" => {
            let reader = req.query.get("reader").cloned().unwrap_or_default();
            if detach(state, &pty_id, &reader) {
                data_response(json::o(vec![("detached", json::s(&reader))]))
            } else {
                not_found(&pty_id)
            }
        }
        "persistentPty.attach" => {
            // WS upgrade: 101 + the stream takeover ("ws"); plain requests
            // get 426 Upgrade Required
            if crate::api::ws::wants_upgrade(req) {
                let key = req.header("sec-websocket-key").unwrap_or_default();
                crate::api::ws::handshake_response(&crate::api::ws::accept_key(&key))
            } else {
                Response::empty(426)
            }
        }
        // ---- ocd API surface (`experimental.persistentPty.*`, `pty.connect*`) ----
        "persistentPty.list" => {
            let sessions = state.ptys.lock().unwrap().list();
            let docs: Vec<J> = sessions.iter().map(|s| s.doc()).collect();
            data_response(json::o(vec![("data", J::Arr(docs))]))
        }
        "persistentPty.read" => {
            // newest pty of the session (or ?ptyID=); scrollback tail from an offset
            let from = req.query.get("offset").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
            let session = match req.query.get("ptyID").cloned().filter(|s| !s.is_empty()) {
                Some(id) => state.ptys.lock().unwrap().get(&id),
                None => state.ptys.lock().unwrap().list().pop(),
            };
            match session {
                Some(s) => {
                    let (bytes, next) = replay(state, &s.id, from);
                    data_response(json::o(vec![
                        ("ptyID", json::s(&s.id)),
                        ("offset", json::n(from as f64)),
                        ("nextOffset", json::n(next as f64)),
                        ("output", json::s(&String::from_utf8_lossy(&bytes))),
                    ]))
                }
                None => not_found("no persistent pty for this session"),
            }
        }
        "persistentPty.snapshot" => {
            match state.ptys.lock().unwrap().get(&pty_id) {
                Some(s) => {
                    let (bytes, total) = replay(state, &s.id, 0);
                    data_response(json::o(vec![
                        ("ptyID", json::s(&s.id)),
                        ("doc", s.doc()),
                        ("snapshot", json::s(&String::from_utf8_lossy(&bytes))),
                        ("bytes", json::n(total as f64)),
                    ]))
                }
                None => not_found(&format!("pty not found: {pty_id}")),
            }
        }
        "persistentPty.shutdown" => {
            // kill the child AND forget the session (the scrollback is lost)
            let id = if pty_id.is_empty() {
                req.body_json()
                    .and_then(|b| b.get("ptyID").and_then(|v| v.as_str()).map(String::from))
                    .unwrap_or_default()
            } else {
                pty_id.clone()
            };
            if id.is_empty() {
                return not_found("ptyID is required (path or body)");
            }
            let killed = kill(state, &id);
            let existed = state.ptys.lock().unwrap().get(&id).is_some();
            if existed {
                state.ptys.lock().unwrap().remove(&id);
            }
            if killed || existed {
                data_response(json::o(vec![("shutdown", json::s(&id))]))
            } else {
                not_found(&format!("pty not found: {id}"))
            }
        }
        "persistentPty.update" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let cols = body.get("cols").and_then(|v| v.as_f64()).unwrap_or(80.0) as u16;
            let rows = body.get("rows").and_then(|v| v.as_f64()).unwrap_or(24.0) as u16;
            if resize(state, &pty_id, cols, rows) {
                data_response(json::o(vec![("ptyID", json::s(&pty_id)), ("cols", json::n(cols as f64)), ("rows", json::n(rows as f64))]))
            } else {
                not_found(&format!("pty not found: {pty_id}"))
            }
        }
        "persistentPty.handoff" => {
            // cross-process handoff: the caller receives the session doc to
            // re-attach (the daemon registry keeps the pty alive in this process)
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let id = body
                .get("ptyID")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(String::from)
                .unwrap_or_else(|| pty_id.clone());
            match state.ptys.lock().unwrap().get(&id) {
                Some(s) => data_response(json::o(vec![
                    ("data", s.doc()),
                    ("replayFrom", json::n(s.total.load(Ordering::Relaxed) as f64)),
                    ("handoff", json::b(true)),
                ])),
                None => not_found(&format!("pty not found: {id}")),
            }
        }
        "pty.connect.token" | "persistentPty.connectToken" => {
            // one-time connect token for the ws takeover
            match state.ptys.lock().unwrap().get(&pty_id) {
                Some(s) => {
                    let token = format!("ptytok_{}", crate::request_tracing::random_hex(16));
                    let expires = (std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_secs_f64()
                        * 1000.0)
                        + 60_000.0;
                    connect_tokens().lock().unwrap().insert(token.clone(), (pty_id.clone(), expires));
                    data_response(json::o(vec![
                        ("ptyID", json::s(&s.id)),
                        ("token", json::s(&token)),
                        ("expires", json::n(expires)),
                    ]))
                }
                None => not_found(&format!("pty not found: {pty_id}")),
            }
        }
        "pty.connect" | "persistentPty.connect" => {
            // token-gated takeover: `?token=` (one-time, from connect-token) or
            // a ws upgrade to /api/pty/:ptyID/ws
            let token = req.query.get("token").cloned().unwrap_or_default();
            if !token.is_empty() {
                let ok = consume_connect_token(&token, &pty_id);
                if !ok {
                    return Response::json(
                        401,
                        json::to_string(&json::o(vec![
                            ("_tag", json::s("UnauthorizedError")),
                            ("message", json::s("invalid or expired pty connect token")),
                        ])),
                    );
                }
            }
            match state.ptys.lock().unwrap().get(&pty_id) {
                Some(s) => {
                    if crate::api::ws::wants_upgrade(req) {
                        let key = req.header("sec-websocket-key").unwrap_or_default();
                        crate::api::ws::handshake_response(&crate::api::ws::accept_key(&key))
                    } else {
                        data_response(s.doc())
                    }
                }
                None => not_found(&format!("pty not found: {pty_id}")),
            }
        }
        _ => Response::empty(404),
    }
}

// ---- ocd-surface helpers ----------------------------------------------------

/// One-time connect tokens: token -> (ptyID, expires_epoch_ms).
static CONNECT_TOKENS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashMap<String, (String, f64)>>> =
    std::sync::OnceLock::new();

fn connect_tokens() -> &'static std::sync::Mutex<std::collections::HashMap<String, (String, f64)>> {
    CONNECT_TOKENS.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

fn consume_connect_token(token: &str, pty_id: &str) -> bool {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
        * 1000.0;
    let mut map = connect_tokens().lock().unwrap();
    map.retain(|_, (_, exp)| *exp > now);
    match map.remove(token) {
        Some((owner, _)) if owner == pty_id => true,
        Some((owner, _)) => {
            // token bound to another pty: put it back so it is not burned
            map.insert(token.to_string(), (owner, now + 60_000.0));
            false
        }
        None => false,
    }
}

fn data_response(doc: J) -> Response {
    Response::json_v(200, &json::o(vec![("data", doc)]))
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn daemon_state() -> Arc<AppState> {
        crate::AppState::new(crate::options::ServerOptions::default())
    }

    fn pty_supported() -> bool {
        std::path::Path::new("/dev/ptmx").exists() && std::path::Path::new("/dev/pts").exists()
    }

    #[test]
    fn spawn_replay_and_persistence() {
        if !pty_supported() {
            eprintln!("skipping: no kernel pty on this host");
            return;
        }
        let state = daemon_state();
        let session = spawn(&state, "echo hello-pty", "/tmp", 80, 24).ok().unwrap();
        // wait for the output to land in the scrollback
        for _ in 0..40 {
            let (bytes, _) = replay(&state, &session.id, 0);
            if String::from_utf8_lossy(&bytes).contains("hello-pty") {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let (bytes, next) = replay(&state, &session.id, 0);
        assert!(String::from_utf8_lossy(&bytes).contains("hello-pty"));
        assert!(next > 0);
        // replay from the end is empty (nothing new since)
        let (bytes2, next2) = replay(&state, &session.id, next);
        assert!(bytes2.is_empty());
        assert_eq!(next2, next);
        // session survives in the registry (outlives its connections)
        assert!(state.ptys.lock().unwrap().get(&session.id).is_some());
        // kill cleans up
        assert!(kill(&state, &session.id));
    }

    #[test]
    fn write_reaches_child_and_survives_detach() {
        if !pty_supported() {
            eprintln!("skipping: no kernel pty on this host");
            return;
        }
        let state = daemon_state();
        let session = spawn(&state, "cat", "/tmp", 80, 24).ok().unwrap();
        std::thread::sleep(Duration::from_millis(150));
        assert!(write_input(&state, &session.id, b"ping-through-pty\n").is_ok());
        for _ in 0..40 {
            let (bytes, _) = replay(&state, &session.id, 0);
            if String::from_utf8_lossy(&bytes).contains("ping-through-pty") {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let (bytes, _) = replay(&state, &session.id, 0);
        assert!(String::from_utf8_lossy(&bytes).contains("ping-through-pty"));
        // attach then detach: the channel dies, the session does not
        let (reader, _rx) = attach(&state, &session.id, 0).unwrap();
        assert!(detach(&state, &session.id, &reader));
        assert!(state.ptys.lock().unwrap().get(&session.id).is_some());
        kill(&state, &session.id);
    }

    #[test]
    fn scrollback_cap_is_enforced() {
        let session = PtySession {
            id: "pty-test".into(),
            command: "test".into(),
            cwd: "/tmp".into(),
            created: 0.0,
            total: AtomicU64::new(0),
            scrollback: Mutex::new(Vec::new()),
            master_write: Mutex::new(None),
            pid: Mutex::new(0),
            exit_code: Mutex::new(None),
            alive: AtomicBool::new(true),
            readers: Mutex::new(Vec::new()),
            attached: AtomicU64::new(0),
            next_reader: AtomicU64::new(1),
        };
        let big = vec![b'x'; SCROLLBACK_CAP + 10_000];
        session.push_scrollback(&big);
        let buf = session.scrollback.lock().unwrap();
        assert_eq!(buf.len(), SCROLLBACK_CAP);
    }

    #[test]
    fn handlers_answer_for_unknown_ptys() {
        let state = daemon_state();
        let req = crate::httpd::Request {
            method: "GET".into(),
            path: "/api/pty/nope".into(),
            query: HashMap::new(),
            headers: HashMap::new(),
            body: vec![],
        };
        let resp = handle(&state, "persistentPty.output", &req, &[("ptyID".into(), "nope".into())]);
        assert_eq!(resp.status, 404);
    }
}
