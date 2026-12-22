//! Background shell: long-running commands outlive the request. `start`
//! spawns detached (the child belongs to the server, not the HTTP request
//! thread), streams stdout+stderr into a capped buffer, and the client
//! polls `output` (offset paging, optional bounded wait) and `kill`.
//! The only `unsafe` is the SIGKILL syscall.

#![allow(dead_code)]
#![allow(unsafe_code)]

use std::collections::HashMap;
use std::io::Read;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::httpd::{Request, Response};
use crate::json::{self, J};
use crate::AppState;

pub const OUTPUT_CAP: usize = 1024 * 1024;

extern "C" {
    #[link_name = "kill"]
    fn sys_kill(pid: i32, sig: i32) -> i32;
}

/// One background run.
pub struct BgShell {
    pub id: String,
    pub command: String,
    pub cwd: String,
    pub created: f64,
    output: Mutex<Vec<u8>>,
    total: AtomicU64,
    pub exit: Mutex<Option<i32>>,
    alive: AtomicBool,
    pub pid: Mutex<u32>,
}

impl BgShell {
    fn push(&self, bytes: &[u8]) {
        let mut buf = self.output.lock().unwrap();
        buf.extend_from_slice(bytes);
        if buf.len() > OUTPUT_CAP {
            let drop = buf.len() - OUTPUT_CAP;
            buf.drain(0..drop);
        }
        self.total.fetch_add(bytes.len() as u64, Ordering::Relaxed);
    }

    fn output_from(&self, offset: u64) -> (String, u64) {
        let buf = self.output.lock().unwrap();
        let total = self.total.load(Ordering::Relaxed);
        let buf_start = total - buf.len() as u64;
        let from = offset.max(buf_start);
        let start = (from - buf_start) as usize;
        (
            String::from_utf8_lossy(&buf[start.min(buf.len())..]).into_owned(),
            total,
        )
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
                match &*self.exit.lock().unwrap() {
                    Some(c) => json::n(*c as f64),
                    None => J::Null,
                },
            ),
            ("alive", json::b(self.alive.load(Ordering::Relaxed))),
            ("bytes", json::n(self.total.load(Ordering::Relaxed) as f64)),
            ("background", json::b(true)),
        ])
    }
}

/// Spawn a detached background run: the request returns immediately; the
/// pump threads keep reading until the child exits on its own.
pub fn start(state: &Arc<AppState>, command: &str, cwd: &str) -> Result<Arc<BgShell>, String> {
    if command.is_empty() {
        return Err("command is required".into());
    }
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
    let mut child = std::process::Command::new(shell)
        .arg("-c")
        .arg(command)
        .current_dir(if cwd.is_empty() { "." } else { cwd })
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn failed: {}", e))?;
    let pid = child.id();
    let session = Arc::new(BgShell {
        id: json::id("shl"),
        command: command.to_string(),
        cwd: cwd.to_string(),
        created: json::now_ms(),
        output: Mutex::new(Vec::new()),
        total: AtomicU64::new(0),
        exit: Mutex::new(None),
        alive: AtomicBool::new(true),
        pid: Mutex::new(pid),
    });
    let stdout = child.stdout.take().ok_or_else(|| "no stdout pipe".to_string())?;
    let stderr = child.stderr.take().ok_or_else(|| "no stderr pipe".to_string())?;
    state.bgshells.lock().unwrap().insert(session.id.clone(), session.clone());

    fn pump<R: Read + Send + 'static>(label: &'static str, pipe: R, session: Arc<BgShell>) {
        std::thread::Builder::new()
            .name(format!("shellbg-{}", label))
            .spawn(move || {
                let mut buf = [0u8; 4096];
                let mut pipe = pipe;
                loop {
                    match pipe.read(&mut buf) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => session.push(&buf[..n]),
                    }
                }
            })
            .ok();
    }
    pump("out", stdout, session.clone());
    pump("err", stderr, session.clone());

    // the reaper: the child handle lives here, not in any request
    let reap_session = session.clone();
    std::thread::Builder::new()
        .name(format!("shellbg-reap-{}", pid))
        .spawn(move || {
            let mut child_guard = child;
            loop {
                match child_guard.try_wait() {
                    Ok(Some(status)) => {
                        *reap_session.exit.lock().unwrap() = Some(status.code().unwrap_or(-1));
                        reap_session.alive.store(false, Ordering::Relaxed);
                        return;
                    }
                    Ok(None) => std::thread::sleep(Duration::from_millis(150)),
                    Err(_) => {
                        reap_session.alive.store(false, Ordering::Relaxed);
                        return;
                    }
                }
            }
        })
        .ok();
    Ok(session)
}

pub fn kill(state: &Arc<AppState>, id: &str) -> bool {
    let session = match state.bgshells.lock().unwrap().get(id) {
        Some(s) => s.clone(),
        None => return false,
    };
    let pid = *session.pid.lock().unwrap() as i32;
    unsafe { sys_kill(pid, 9) };
    session.alive.store(false, Ordering::Relaxed);
    true
}

/// The background shell handlers: `shell.list/create/get/output` keep their
/// wire shape; create no longer blocks — it returns the running doc at once
/// (long-running commands outlive the request, per the group contract).
pub fn handle(
    state: &Arc<AppState>,
    op: &str,
    req: &Request,
    params: &[(String, String)],
) -> Response {
    let dir_ref = crate::location::request_ref(req);
    // the id arrives as a path segment (`/api/shell/:id`) or a query param
    let id_of = || {
        params
            .iter()
            .find(|(k, _)| k == "id")
            .map(|(_, v)| v.clone())
            .filter(|v| !v.is_empty())
            .or_else(|| req.query.get("id").cloned())
            .unwrap_or_default()
    };
    match op {
        "shell.list" => {
            let shells = state.bgshells.lock().unwrap();
            let mut out: Vec<J> = shells.values().map(|s| s.doc()).collect();
            out.sort_by(|a, b| {
                a.get("created")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0)
                    .partial_cmp(&b.get("created").and_then(|v| v.as_f64()).unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            crate::location::response(&dir_ref.directory, json::o(vec![("shells", J::Arr(out))]))
        }
        "shell.create" => {
            let body = req.body_json().unwrap_or(J::Obj(vec![]));
            let command = body
                .get("command")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            if command.is_empty() {
                return crate::middleware::schema_error::invalid_request(
                    "command is required",
                    Some("command"),
                );
            }
            let cwd = body
                .get("cwd")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| dir_ref.directory.clone());
            match start(state, &command, &cwd) {
                Ok(session) => crate::location::response(&dir_ref.directory, session.doc()),
                Err(e) => crate::middleware::schema_error::invalid_request(&e, Some("command")),
            }
        }
        "shell.get" => {
            let id = id_of();
            match state.bgshells.lock().unwrap().get(&id) {
                Some(s) => crate::location::response(&dir_ref.directory, s.doc()),
                None => shell_not_found(&id),
            }
        }
        "shell.output" => {
            let id = id_of();
            let offset = req
                .query
                .get("offset")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0);
            let wait_ms = req
                .query
                .get("wait")
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
                .min(10_000);
            let session = match state.bgshells.lock().unwrap().get(&id) {
                Some(s) => s.clone(),
                None => return shell_not_found(&id),
            };
            // optional bounded wait: block until exit or the timeout
            let deadline = std::time::Instant::now() + Duration::from_millis(wait_ms);
            while session.alive.load(Ordering::Relaxed) && std::time::Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(50));
            }
            let (text, total) = session.output_from(offset);
            // read the exit under one short guard (no borrows across the doc)
            let (alive, exit_doc) = {
                let exit = session.exit.lock().unwrap();
                (
                    session.alive.load(Ordering::Relaxed),
                    match &*exit {
                        Some(c) => json::n(*c as f64),
                        None => J::Null,
                    },
                )
            };
            crate::location::response(
                &dir_ref.directory,
                json::o(vec![
                    ("output", json::s(&text)),
                    ("offset", json::n(offset as f64)),
                    ("nextOffset", json::n(total as f64)),
                    ("alive", json::b(alive)),
                    ("exit", exit_doc),
                ]),
            )
        }
        "shell.kill" => {
            let id = id_of();
            if kill(state, &id) {
                Response::empty(204)
            } else {
                shell_not_found(&id)
            }
        }
        // `shell.remove` (ocd): kill (if alive) AND forget the run
        "shell.remove" => {
            let id = id_of();
            let removed = state.bgshells.lock().unwrap().remove(&id).is_some();
            if !removed {
                return shell_not_found(&id);
            }
            let _ = kill(state, &id);
            Response::empty(204)
        }
        _ => Response::empty(404),
    }
}

fn shell_not_found(id: &str) -> Response {
    Response::json(
        404,
        json::to_string(&json::o(vec![
            ("_tag", json::s("ShellNotFoundError")),
            ("message", json::s(format!("Shell command not found: {}", id))),
        ])),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> Arc<AppState> {
        crate::AppState::new(crate::options::ServerOptions::default())
    }

    #[test]
    fn run_outlives_the_request() {
        let st = state();
        // start returns immediately (no blocking on a sleeping child)
        let began = std::time::Instant::now();
        let shell = start(&st, "sleep 2; echo background-done", "/tmp").unwrap();
        assert!(began.elapsed() < Duration::from_millis(500), "start blocked the request");
        assert!(shell.alive.load(Ordering::Relaxed));
        // the run is listed while alive
        assert!(st.bgshells.lock().unwrap().get(&shell.id).is_some());
        // wait for the exit and capture the output (bounded wait on the poll)
        let mut done = false;
        for _ in 0..50 {
            if !shell.alive.load(Ordering::Relaxed) {
                done = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(done, "child should exit on its own");
        let (text, _) = shell.output_from(0);
        assert!(text.contains("background-done"));
        assert_eq!(*shell.exit.lock().unwrap(), Some(0));
    }

    #[test]
    fn kill_stops_a_run() {
        let st = state();
        let shell = start(&st, "sleep 30", "/tmp").unwrap();
        assert!(shell.alive.load(Ordering::Relaxed));
        assert!(kill(&st, &shell.id));
        // exit eventually reflects the kill
        for _ in 0..30 {
            if shell.exit.lock().unwrap().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(shell.exit.lock().unwrap().is_some());
    }

    #[test]
    fn output_paging_from_offset() {
        let st = state();
        let shell = start(&st, "echo one", "/tmp").unwrap();
        for _ in 0..30 {
            if shell.exit.lock().unwrap().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let (text, total) = shell.output_from(0);
        assert!(text.contains("one"));
        let (text2, _) = shell.output_from(total);
        assert!(text2.is_empty());
    }
}
