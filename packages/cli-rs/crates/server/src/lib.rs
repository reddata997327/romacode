// romacode-server — the native romacode server.
//
// std-only HTTP/1.1 + SSE implementation of the romacode API surface the TUI
// needs to boot and chat. Stage 1: sessions CRUD, messages (echo agent),
// SSE event feed, config/project/agent/provider/command/location/fs stubs,
// plus the service lifecycle the native client expects:
//   * `serve --service`  managed background service: writes the registration
//     file (`<state>/service[-<channel>].json`, mode 0600) the client probes,
//     honors the per-channel service config (`<config>/service[-<channel>].json`).
//   * `serve --stdio --port 0`  private server: prints `{"url": ...}` as the
//     first stdout line and exits when stdin closes (the stdin lease).
//   * `GET /api/info`  `{version, pid, ...}` health/version handshake; the
//     pid must match the registration file.
//   * Basic auth `romacode:<password>` on `/api/*`; the password comes from
//     `ROMACODE_PASSWORD` / `ROMACODE_SERVER_PASSWORD` or the service config.
//
// No external crates. One binary. Zero Bun/Node.

pub mod httpd;
pub mod json;

use httpd::{match_route, read_request, segments, write_response, Request, Response};
use json::{n, o, s, J};
use std::collections::HashMap;
use std::io::{BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

/// The project id stage 1 serves every directory under.
const PROJ: &str = "proj_romacode";

/// The managed service port (`0xC0DE`), shared by the `latest`/`dev`/`beta`/`next` channels.
const SERVICE_PORT: u16 = 0xC0DE;

/// The server version reported by `/api/info` and `--version`. The client compares this
/// against its own version to decide whether a running service must be replaced, so a
/// build can pin it with `ROMACODE_VERSION`.
fn version() -> String {
    std::env::var("ROMACODE_VERSION").unwrap_or_else(|_| "2.4.3".to_string())
}

struct App {
    store: Mutex<Store>,
    bus: Bus,
    verbose: bool,
    cwd: String,
    data_dir: PathBuf,
    /// The host the server bound (loopback for wildcard binds), for `/api/info`.
    host: String,
    /// The port the server bound.
    port: u16,
}

// ---------- ids ----------

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn rand_hex(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    if std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut buf))
        .is_err()
    {
        let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
        let c = COUNTER.fetch_add(1, Ordering::Relaxed) as u64;
        let x = t ^ (c << 32) ^ (std::process::id() as u64) ^ 0x9E3779B97F4A7C15;
        buf.iter_mut().enumerate().for_each(|(i, b)| *b = (x >> ((i % 8) * 8)) as u8);
    }
    buf.iter().map(|b| format!("{:02x}", b)).collect()
}

fn random_password() -> String {
    // 32 bytes from the OS CSPRNG, base64url-encoded (43 chars, no padding).
    base64url_encode(&rand_bytes_raw(32), true)
}

fn rand_bytes_raw(n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    if std::fs::File::open("/dev/urandom")
        .and_then(|mut f| std::io::Read::read_exact(&mut f, &mut buf))
        .is_ok()
    {
        return buf;
    }
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64;
    let mut state = t ^ (std::process::id() as u64) << 32;
    (0..n)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 24) as u8
        })
        .collect()
}

fn base64url_encode(bytes: &[u8], padded: bool) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 63] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(triple >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[triple as usize & 63] as char);
        }
    }
    if padded {
        while out.len() % 4 != 0 {
            out.push('=');
        }
    }
    out
}

/// Standard base64 (`base64::engine::general_purpose::STANDARD` compatible), for Basic auth.
fn base64_std(bytes: &[u8]) -> String {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHABET[(triple >> 18) as usize & 63] as char);
        out.push(ALPHABET[(triple >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(ALPHABET[(triple >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHABET[triple as usize & 63] as char);
        }
    }
    while out.len() % 4 != 0 {
        out.push('=');
    }
    out
}

fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as f64
}

fn service_url(hostname: &str, port: u16) -> String {
    let host = if hostname.contains(':') { format!("[{hostname}]") } else { hostname.to_string() };
    format!("http://{host}:{port}")
}

// ---------- directories (mirrors crates/local/src/paths.rs + channel.rs) ----------

fn home_dir() -> PathBuf {
    // `ROMACODE_TEST_HOME` overrides only the home directory, as Paths::from_vars does.
    if let Some(home) = std::env::var("ROMACODE_TEST_HOME").ok().filter(|v| !v.is_empty()) {
        return PathBuf::from(home);
    }
    for name in ["USERPROFILE", "HOME"] {
        if let Some(home) = std::env::var(name).ok().filter(|v| !v.is_empty()) {
            return PathBuf::from(home);
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn state_dir() -> PathBuf {
    let root = match std::env::var("XDG_STATE_HOME").ok().filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home_dir().join(".local").join("state"),
    };
    root.join("romacode")
}

fn config_dir() -> PathBuf {
    // `ROMACODE_CONFIG_DIR` replaces only config, as Paths::from_vars does.
    if let Some(dir) = std::env::var("ROMACODE_CONFIG_DIR").ok().filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    let root = match std::env::var("XDG_CONFIG_HOME").ok().filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home_dir().join(".config"),
    };
    root.join("romacode")
}

fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var("ROMACODE_DATA").ok().filter(|v| !v.is_empty()) {
        return PathBuf::from(dir);
    }
    let root = match std::env::var("XDG_DATA_HOME").ok().filter(|v| !v.is_empty()) {
        Some(dir) => PathBuf::from(dir),
        None => home_dir().join(".local").join("share"),
    };
    root.join("romacode")
}

fn channel() -> String {
    std::env::var("ROMACODE_CHANNEL").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "latest".to_string())
}

/// `channel::filename`: `service.json` for the shared channels, else
/// `service-<channel>.json` with each character outside `[a-zA-Z0-9._-]` replaced by `-`.
fn service_filename(channel: &str) -> String {
    let shared = matches!(channel, "latest" | "dev" | "beta" | "next");
    if shared {
        return "service.json".to_string();
    }
    let sanitized: String = channel
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-' { c } else { '-' })
        .collect();
    format!("service-{sanitized}.json")
}

/// The registration (`Service.Info`) the client probes: `{id, version, url, pid, password}`,
/// written with mode 0600. A corrupt or missing file counts as "no service" for clients.
fn registration_path() -> PathBuf {
    state_dir().join(service_filename(&channel()))
}

/// The per-channel service config (`ServiceConfig.Info`): `{port, hostname, password, cors, env}`.
fn service_config() -> J {
    let file = config_dir().join(service_filename(&channel()));
    if let Ok(text) = std::fs::read_to_string(&file) {
        if let Ok(value) = json::parse(&text) {
            return value;
        }
    }
    J::Obj(vec![])
}

fn write_registration(hostname: &str, port: u16, password: &str) -> std::io::Result<PathBuf> {
    let file = registration_path();
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let reg = o(vec![
        ("id", s(&format!("{}-{}", rand_hex(8), rand_hex(8)))),
        ("version", s(&version())),
        ("url", s(&service_url(hostname, port))),
        ("pid", n(std::process::id() as f64)),
        ("password", s(password)),
    ]);
    let text = json::to_string(&reg);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        let mut file_handle = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(&file)?;
        file_handle.write_all(text.as_bytes())?;
        file_handle.flush()?;
    }
    #[cfg(not(unix))]
    std::fs::write(&file, text)?;
    Ok(file)
}

// ---------- persistence ----------

struct Store {
    sessions: Vec<J>,
    messages: HashMap<String, Vec<J>>,
}

impl Store {
    fn load(data_dir: &std::path::Path) -> Store {
        let mut sessions = Vec::new();
        let mut messages = HashMap::new();
        let f = data_dir.join("storage/sessions.json");
        if let Ok(txt) = std::fs::read_to_string(&f) {
            if let Ok(J::Arr(items)) = json::parse(&txt) {
                sessions = items;
            }
        }
        let mdir = data_dir.join("storage/messages");
        if let Ok(rd) = std::fs::read_dir(&mdir) {
            for e in rd.flatten() {
                let sid = e.file_name().into_string().unwrap_or_default();
                if let Ok(txt) = std::fs::read_to_string(e.path()) {
                    if let Ok(J::Arr(items)) = json::parse(&txt) {
                        messages.insert(sid, items);
                    }
                }
            }
        }
        Store { sessions, messages }
    }

    fn save_sessions(&self, data_dir: &std::path::Path) {
        let f = data_dir.join("storage/sessions.json");
        let _ = std::fs::create_dir_all(f.parent().unwrap());
        let tmp = f.with_extension("tmp");
        let _ = std::fs::write(&tmp, json::to_string(&J::Arr(self.sessions.clone())));
        let _ = std::fs::rename(&tmp, &f);
    }

    fn save_messages(&self, sid: &str, data_dir: &std::path::Path) {
        let dir = data_dir.join("storage/messages");
        let _ = std::fs::create_dir_all(&dir);
        let arr = self.messages.get(sid).cloned().unwrap_or_default();
        let f = dir.join(sid);
        let tmp = f.with_extension("tmp");
        let _ = std::fs::write(&tmp, json::to_string(&J::Arr(arr)));
        let _ = std::fs::rename(&tmp, &f);
    }
}

// ---------- SSE bus ----------

#[derive(Default)]
struct Bus {
    clients: Mutex<Vec<Arc<Mutex<TcpStream>>>>,
}

impl Bus {
    fn register(&self, stream: &TcpStream) -> Arc<Mutex<TcpStream>> {
        let arc = Arc::new(Mutex::new(stream.try_clone().unwrap()));
        self.clients.lock().unwrap().push(arc.clone());
        arc
    }
    fn unregister(&self, arc: &Arc<Mutex<TcpStream>>) {
        self.clients.lock().unwrap().retain(|c| !Arc::ptr_eq(c, arc));
    }
    fn raw(&self, line: &str) {
        let cs = self.clients.lock().unwrap();
        for c in cs.iter() {
            let mut g = c.lock().unwrap();
            let _ = g.write_all(line.as_bytes()).and_then(|_| g.flush());
        }
    }
    fn publish(&self, event: &J) {
        self.raw(&format!("data: {}\n\n", json::to_string(event)));
    }
}

// ---------- builders (api-types shapes) ----------

fn session_obj(app: &App, id: &str, title: &str, created: f64, updated: f64) -> J {
    o(vec![
        ("id", s(id)),
        ("projectID", s(PROJ)),
        ("cost", n(0.0)),
        (
            "tokens",
            o(vec![
                ("input", n(0.0)),
                ("output", n(0.0)),
                ("reasoning", n(0.0)),
                (
                    "cache",
                    o(vec![("input", n(0.0)), ("output", n(0.0)), ("reasoning", n(0.0))]),
                ),
            ]),
        ),
        ("time", o(vec![("created", n(created)), ("updated", n(updated))])),
        ("title", s(title)),
        ("location", o(vec![("directory", s(&app.cwd))])),
    ])
}

fn user_msg(id: &str, text: &str, created: f64) -> J {
    o(vec![
        ("id", s(id)),
        ("time", o(vec![("created", n(created))])),
        ("text", s(text)),
        ("type", s("user")),
    ])
}

fn synthetic_msg(id: &str, text: &str, created: f64) -> J {
    o(vec![
        ("id", s(id)),
        ("time", o(vec![("created", n(created))])),
        ("text", s(text)),
        ("description", s("stage-1 echo agent (no LLM provider wired yet)")),
        ("type", s("synthetic")),
    ])
}

fn paged(data: Vec<J>) -> Response {
    Response::json(
        200,
        json::to_string(&o(vec![("data", J::Arr(data)), ("cursor", J::Obj(vec![]))])),
    )
}

fn err(status: u16, msg: &str) -> Response {
    Response::json(status, json::to_string(&o(vec![("error", s(msg))])))
}

fn unauthorized() -> Response {
    Response::json(401, json::to_string(&o(vec![("_tag", s("UnauthorizedError"))])))
}

// ---------- auth ----------

/// `Basic base64("romacode:<password>")`, the credentials the native client sends
/// (`Auth::password`) and the standalone lease sets through `ROMACODE_PASSWORD`.
fn expected_authorization(password: &str) -> String {
    format!("Basic {}", base64_std(format!("romacode:{password}").as_bytes()))
}

fn request_authorized(req: &Request, password: &str) -> bool {
    match req.header("authorization") {
        Some(given) => given.trim() == expected_authorization(password),
        None => false,
    }
}

// ---------- dispatch ----------

fn dispatch(app: &Arc<App>, password: &str, req: &Request) -> Response {
    let segs = segments(&req.path);
    let m = req.method.as_str();
    if m == "OPTIONS" {
        return Response::json(204, String::new());
    }
    if req.path == "/healthcheck" {
        return Response::json(200, json::to_string(&o(vec![("ok", J::Bool(true))])));
    }

    // Everything under /api/* requires the lease password; the client always has it
    // (registration file or the standalone lease env).
    if req.path == "/api" || req.path.starts_with("/api/") {
        if !request_authorized(req, password) {
            return unauthorized();
        }
    }

    if let Some(_) = match_route(&["api", "info"], &segs) {
        if m == "GET" {
            let url = service_url(&app.host, app.port);
            let tmp = std::env::temp_dir().join("romacode").to_string_lossy().into_owned();
            return Response::json(
                200,
                json::to_string(&o(vec![
                    ("version", s(&version())),
                    ("pid", n(std::process::id() as f64)),
                    ("hostname", s(&app.host)),
                    ("urls", J::Arr(vec![s(&url)])),
                    ("paths", o(vec![("tmp", s(&tmp))])),
                    ("capabilities", o(vec![("persistentPty", J::Bool(false))])),
                ])),
            );
        }
        return err(405, "method not allowed");
    }

    if let Some(_) = match_route(&["api", "event"], &segs) {
        if m == "GET" {
            return sse_route(app); // hijacks the connection
        }
        return err(405, "method not allowed");
    }

    if let Some(_) = match_route(&["api", "location"], &segs) {
        if m == "GET" {
            return Response::json(
                200,
                json::to_string(&o(vec![
                    ("directory", s(&app.cwd)),
                    (
                        "project",
                        o(vec![("id", s(PROJ)), ("directory", s(&app.cwd)), ("canonical", s(&app.cwd))]),
                    ),
                ])),
            );
        }
        if m == "POST" {
            return Response::json(200, "true".into());
        }
        return err(405, "method not allowed");
    }

    if let Some(_) = match_route(&["api", "fs", "list"], &segs) {
        if m == "GET" {
            return Response::json(
                200,
                json::to_string(&o(vec![
                    ("location", o(vec![("directory", s(&app.cwd))])),
                    ("data", J::Arr(vec![])),
                ])),
            );
        }
        return err(405, "method not allowed");
    }

    if let Some(_) = match_route(&["api", "fs", "find"], &segs) {
        if m == "GET" {
            return Response::json(
                200,
                json::to_string(&o(vec![
                    ("location", o(vec![("directory", s(&app.cwd))])),
                    ("data", J::Arr(vec![])),
                ])),
            );
        }
        return err(405, "method not allowed");
    }

    // api/*
    if let Some(params) = match_route(&["api", "session"], &segs) {
        let _ = params;
        return match m {
            "GET" => list_sessions(app),
            "POST" => create_session(app, req),
            _ => err(405, "method not allowed"),
        };
    }
    if let Some(_) = match_route(&["api", "session", "active"], &segs) {
        return paged(vec![]);
    }
    if let Some(params) = match_route(&["api", "session", ":sessionID"], &segs) {
        let sid = &params[0].1;
        return match m {
            "GET" => get_session(app, sid),
            "PATCH" => patch_session(app, sid, req),
            "DELETE" => delete_session(app, sid),
            _ => err(405, "method not allowed"),
        };
    }
    if let Some(params) = match_route(&["api", "session", ":sessionID", "message"], &segs) {
        let sid = &params[0].1;
        return match m {
            "GET" => list_messages(app, sid),
            "POST" => post_message(app, sid, req),
            _ => err(405, "method not allowed"),
        };
    }
    if let Some(params) = match_route(&["api", "session", ":sessionID", "prompt"], &segs) {
        let sid = &params[0].1;
        if m == "POST" {
            return post_message(app, sid, req);
        }
        return err(405, "method not allowed");
    }
    if let Some(params) = match_route(&["api", "session", ":sessionID", "interrupt"], &segs) {
        let sid = &params[0].1;
        if m == "POST" {
            touch_session(app, sid);
            return Response::json(200, "true".into());
        }
        return err(405, "method not allowed");
    }
    if let Some(_) = match_route(&["api", "config"], &segs) {
        return Response::json(
            200,
            json::to_string(&o(vec![
                ("theme", s("romacode")),
                ("autoupdate", J::Bool(false)),
                ("share", s("disabled")),
            ])),
        );
    }
    if let Some(_) = match_route(&["api", "project"], &segs) {
        return paged(vec![o(vec![
            ("id", s(PROJ)),
            ("worktree", s(&app.cwd)),
            ("directory", s(&app.cwd)),
            ("time", o(vec![("created", n(0.0))])),
        ])]);
    }
    if let Some(_) = match_route(&["api", "agent"], &segs) {
        return paged(vec![]); // stage 2: real agent registry
    }
    if let Some(_) = match_route(&["api", "provider"], &segs) {
        return paged(vec![]); // stage 2: provider registry
    }
    if let Some(_) = match_route(&["api", "command"], &segs) {
        return paged(vec![]);
    }
    err(404, "no such route (romacode-server stage 1)")
}

// ---------- handlers ----------

fn list_sessions(app: &Arc<App>) -> Response {
    let st = app.store.lock().unwrap();
    let mut data: Vec<J> = st.sessions.clone();
    data.sort_by(|a, b| {
        let t = |s: &J| s.get("time").and_then(|t| t.get("updated")).and_then(|v| v.as_f64()).unwrap_or(0.0);
        t(b).partial_cmp(&t(a)).unwrap_or(std::cmp::Ordering::Equal)
    });
    paged(data)
}

fn create_session(app: &Arc<App>, req: &Request) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let title = body
        .get("title")
        .and_then(|v| v.as_str())
        .map(|x| x.to_string())
        .unwrap_or_else(|| "New session".to_string());
    let id = format!("ses_{}", rand_hex(10));
    let t = now_ms();
    let ses = session_obj(app, &id, &title, t, t);
    {
        let mut st = app.store.lock().unwrap();
        st.sessions.push(ses.clone());
        st.messages.insert(id.clone(), vec![]);
        st.save_sessions(&app.data_dir);
    }
    app.bus.publish(&o(vec![
        ("type", s("session.updated")),
        ("properties", o(vec![("info", ses.clone())])),
    ]));
    Response::json(201, json::to_string(&ses))
}

fn find_session<'a>(st: &'a Store, sid: &str) -> Option<J> {
    st.sessions.iter().find(|x| x.get("id").and_then(|v| v.as_str()) == Some(sid)).cloned()
}

fn get_session(app: &Arc<App>, sid: &str) -> Response {
    let st = app.store.lock().unwrap();
    match find_session(&st, sid) {
        Some(ses) => Response::json(200, json::to_string(&ses)),
        None => err(404, "session not found"),
    }
}

fn patch_session(app: &Arc<App>, sid: &str, req: &Request) -> Response {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut st = app.store.lock().unwrap();
    if let Some(pos) = st.sessions.iter().position(|x| x.get("id").and_then(|v| v.as_str()) == Some(sid)) {
        let ses = &mut st.sessions[pos];
        if let Some(t) = body.get("title").and_then(|v| v.as_str()) {
            *ses = set_field(ses, "title", s(t));
        }
        *ses = set_field(ses, "time", o(vec![("created", n(get_time(ses, "created"))), ("updated", n(now_ms()))]));
        let out = ses.clone();
        st.save_sessions(&app.data_dir);
        drop(st);
        app.bus.publish(&o(vec![
            ("type", s("session.updated")),
            ("properties", o(vec![("info", out.clone())])),
        ]));
        return Response::json(200, json::to_string(&out));
    }
    err(404, "session not found")
}

fn get_time(ses: &J, which: &str) -> f64 {
    ses.get("time").and_then(|t| t.get(which)).and_then(|v| v.as_f64()).unwrap_or(0.0)
}

/// Immutable-style field replacement on an Obj value.
fn set_field(v: &J, key: &str, val: J) -> J {
    match v {
        J::Obj(pairs) => {
            let mut out: Vec<(String, J)> = pairs.clone();
            if let Some(slot) = out.iter_mut().find(|(k, _)| k == key) {
                slot.1 = val;
            } else {
                out.push((key.to_string(), val));
            }
            J::Obj(out)
        }
        _ => v.clone(),
    }
}

fn delete_session(app: &Arc<App>, sid: &str) -> Response {
    let mut st = app.store.lock().unwrap();
    let before = st.sessions.len();
    st.sessions.retain(|x| x.get("id").and_then(|v| v.as_str()) != Some(sid));
    st.messages.remove(sid);
    st.save_sessions(&app.data_dir);
    let _ = std::fs::remove_file(app.data_dir.join("storage/messages").join(sid));
    if st.sessions.len() == before {
        return err(404, "session not found");
    }
    drop(st);
    app.bus.publish(&o(vec![
        ("type", s("session.deleted")),
        ("properties", o(vec![("sessionID", s(sid))])),
    ]));
    Response::json(200, "true".into())
}

fn touch_session(app: &Arc<App>, sid: &str) {
    let mut st = app.store.lock().unwrap();
    if let Some(pos) = st.sessions.iter().position(|x| x.get("id").and_then(|v| v.as_str()) == Some(sid)) {
        let ses = &mut st.sessions[pos];
        *ses = set_field(ses, "time", o(vec![("created", n(get_time(ses, "created"))), ("updated", n(now_ms()))]));
        st.save_sessions(&app.data_dir);
    }
}

fn list_messages(app: &Arc<App>, sid: &str) -> Response {
    let st = app.store.lock().unwrap();
    match st.messages.get(sid) {
        Some(msgs) => {
            let mut data: Vec<J> = msgs.clone();
            data.sort_by(|a, b| {
                let t = |s: &J| s.get("time").and_then(|t| t.get("created")).and_then(|v| v.as_f64()).unwrap_or(0.0);
                t(a).partial_cmp(&t(b)).unwrap_or(std::cmp::Ordering::Equal)
            });
            paged(data)
        }
        None => {
            if find_session(&st, sid).is_some() {
                paged(vec![])
            } else {
                err(404, "session not found")
            }
        }
    }
}

fn post_message(app: &Arc<App>, sid: &str, req: &Request) -> Response {
    // text inline, or first text part
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let text = body
        .get("text")
        .and_then(|v| v.as_str())
        .map(|x| x.to_string())
        .or_else(|| {
            body.get("parts").and_then(|v| v.as_arr()).and_then(|parts| {
                parts
                    .iter()
                    .find(|p| p.get("type").and_then(|t| t.as_str()) == Some("text"))
                    .and_then(|p| p.get("text"))
                    .and_then(|t| t.as_str())
                    .map(|x| x.to_string())
            })
        })
        .unwrap_or_default();

    let user = user_msg(&format!("msg_{}", rand_hex(10)), &text, now_ms());
    let reply_text = format!(
        "[romacode-server · stage 1 echo agent]\nReceived your message:\n\n{}\n\n(Sessions, storage and the SSE event feed are live; LLM provider streaming lands in stage 2.)",
        if text.is_empty() { "(empty)" } else { &text }
    );
    let reply = synthetic_msg(&format!("msg_{}", rand_hex(10)), &reply_text, now_ms());

    {
        let mut st = app.store.lock().unwrap();
        if find_session(&st, sid).is_none() {
            return err(404, "session not found");
        }
        st.messages.entry(sid.to_string()).or_default().push(user.clone());
        st.messages.entry(sid.to_string()).or_default().push(reply.clone());
        st.save_messages(sid, &app.data_dir);
        if let Some(pos) = st.sessions.iter().position(|x| x.get("id").and_then(|v| v.as_str()) == Some(sid)) {
            let ses = &mut st.sessions[pos];
            *ses = set_field(ses, "time", o(vec![("created", n(get_time(ses, "created"))), ("updated", n(now_ms()))]));
        }
        st.save_sessions(&app.data_dir);
    }
    app.bus.publish(&o(vec![
        ("type", s("message.updated")),
        ("properties", o(vec![("info", user.clone())])),
    ]));
    app.bus.publish(&o(vec![
        ("type", s("message.updated")),
        ("properties", o(vec![("info", reply.clone())])),
    ]));
    Response::json(200, json::to_string(&user))
}

// ---------- SSE ----------

fn sse_route(app: &Arc<App>) -> Response {
    let _ = app; // symmetry with other handlers; bus holds no per-route state
    Response::sse()
}

fn run_sse(app: &Arc<App>, stream: &mut TcpStream) {
    if write_response(stream, &sse_route(app), true).is_err() {
        return;
    }
    let arc = app.bus.register(stream);
    let _ = arc.lock().unwrap().write_all(b"data: {\"type\":\"server.connected\",\"properties\":{}}\n\n");
    // Block until the client goes away; the bus writes from other threads.
    let mut buf = [0u8; 256];
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    use std::io::Read;
    loop {
        match reader.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(_) => {}
        }
    }
    app.bus.unregister(&arc);
}

// ---------- connection loop ----------

fn handle_conn(app: Arc<App>, password: Arc<String>, stream: TcpStream) {
    let peer = stream.peer_addr().map(|a| a.to_string()).unwrap_or_default();
    let mut writer = match stream.try_clone() {
        Ok(w) => w,
        Err(_) => return,
    };
    let mut reader = BufReader::new(stream);
    loop {
        let _ = reader.get_ref().set_read_timeout(Some(std::time::Duration::from_secs(75)));
        let req = match read_request(&mut reader) {
            Ok(Some(r)) => r,
            Ok(None) => return,
            Err(_) => return,
        };
        if app.verbose {
            eprintln!("[req] {} {} ({})", req.method, req.path, peer);
        }
        if req.path == "/api/event" && req.method == "GET" {
            // SSE: no read timeout, hijack connection
            let _ = reader.get_ref().set_read_timeout(None);
            let mut writer_for_sse = match reader.get_ref().try_clone() {
                Ok(w) => w,
                Err(_) => return,
            };
            run_sse(&app, &mut writer_for_sse);
            return;
        }
        let keep = req
            .header("connection")
            .map(|v| !v.eq_ignore_ascii_case("close"))
            .unwrap_or(true);
        let resp = dispatch(&app, &password, &req);
        if write_response(&mut writer, &resp, keep).is_err() || !keep {
            return;
        }
    }
}

// ---------- lifecycle ----------

/// Parsed `serve` input, as the native CLI passes it on.
#[derive(Debug, Clone, Default)]
pub struct ServeOptions {
    pub mode: Mode,
    pub hostname: Option<String>,
    pub port: Option<u16>,
    pub print_logs: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Default,
    Service,
    Stdio,
}

fn parse_args<I: IntoIterator<Item = String>>(args: I) -> Result<ServeOptions, String> {
    let mut opts = ServeOptions::default();
    let mut it = args.into_iter().peekable();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--service" => opts.mode = Mode::Service,
            "--stdio" => opts.mode = Mode::Stdio,
            "--port" => {
                let v = it.next().ok_or("--port needs a value")?;
                opts.port = Some(v.parse().map_err(|_| format!("invalid --port {v}"))?);
            }
            "--hostname" => {
                let v = it.next().ok_or("--hostname needs a value")?;
                opts.hostname = Some(v);
            }
            "--print-logs" => opts.print_logs = true,
            "--log-level" | "--mdns-domain" | "--cors" => {
                let _ = it.next();
            }
            "--log-level=DEBUG" | "--pure" | "--mdns" => {}
            "--version" => {
                println!("romacode-server v{}", version());
                std::process::exit(0);
            }
            "--help" | "-h" => {
                println!(
                    "romacode-server — the romacode server\n\n\
                     Usage: romacode-server [--port <n>] [--hostname <host>] [--service | --stdio] [--print-logs] [--version]"
                );
                std::process::exit(0);
            }
            other => {
                eprintln!("[romacode-server] ignoring unsupported flag: {other}");
            }
        }
    }
    Ok(opts)
}

fn resolve_password(mode: Mode, config: &J) -> (String, bool) {
    let from_env = || {
        std::env::var("ROMACODE_PASSWORD")
            .ok()
            .filter(|v| !v.is_empty())
            .or_else(|| std::env::var("ROMACODE_SERVER_PASSWORD").ok().filter(|v| !v.is_empty()))
    };
    match mode {
        Mode::Service => {
            if let Some(saved) = config.get("password").and_then(|v| v.as_str()).filter(|v| !v.is_empty()) {
                return (saved.to_string(), false);
            }
            match from_env() {
                Some(p) => (p, false),
                None => (random_password(), true),
            }
        }
        _ => match from_env() {
            Some(p) => (p, false),
            None => (random_password(), true),
        },
    }
}

fn accept_loop(listener: TcpListener, app: Arc<App>, password: Arc<String>) {
    for conn in listener.incoming() {
        match conn {
            Ok(stream) => {
                let app2 = app.clone();
                let password2 = password.clone();
                std::thread::spawn(move || handle_conn(app2, password2, stream));
            }
            Err(_) => continue,
        }
    }
}

/// Entry point: `romacode-server [--port <n>] [--hostname <host>] [--service | --stdio] ...`.
/// Returns when the server should stop (stdin lease in stdio mode); the process exits 0.
pub fn serve_from_cli_args<I: IntoIterator<Item = String>>(args: I) -> Result<(), String> {
    let opts = parse_args(args)?;
    run(opts)
}

/// Library entry the native CLI's `serve` command calls.
pub fn run(opts: ServeOptions) -> Result<(), String> {
    let config = if opts.mode == Mode::Service { service_config() } else { J::Obj(vec![]) };
    let (password, generated) = resolve_password(opts.mode, &config);

    // In stdio mode the lease password must not leak into the environment tools inherit.
    if opts.mode == Mode::Stdio {
        std::env::remove_var("ROMACODE_PASSWORD");
        std::env::remove_var("ROMACODE_SERVER_PASSWORD");
    }

    let hostname = opts
        .hostname
        .or_else(|| config.get("hostname").and_then(|v| v.as_str()).map(str::to_string))
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let port = opts
        .port
        .or_else(|| config.get("port").and_then(|v| v.as_f64()).map(|p| p as u16))
        .unwrap_or(if opts.mode == Mode::Stdio { 0 } else { SERVICE_PORT });

    // A sandbox may deny $HOME; the service then keeps the cwd it was launched from.
    if opts.mode == Mode::Service {
        let home = home_dir();
        if let Err(cause) = std::env::set_current_dir(&home) {
            eprintln!("failed to change service directory to home: {cause}");
        }
    }

    let data = data_dir();
    let _ = std::fs::create_dir_all(data.join("storage/messages"));

    let cwd = std::env::current_dir().unwrap_or_default().to_string_lossy().into_owned();

    let listener = TcpListener::bind((hostname.as_str(), port)).map_err(|e| match e.kind() {
        std::io::ErrorKind::AddrInUse => format!(
            "Managed service port {port} on {hostname} is already in use. Configure another port with \
             `romacode service set port <port>` and start the service again."
        ),
        _ => format!("cannot bind {hostname}:{port}: {e}"),
    })?;
    let bound = listener.local_addr().map_err(|e| format!("cannot inspect bound port: {e}"))?;

    // Wildcard binds also listen on loopback, which is all the client needs.
    let host = if hostname == "0.0.0.0" || hostname == "::" { "127.0.0.1".to_string() } else { hostname.clone() };

    let app = Arc::new(App {
        store: Mutex::new(Store::load(&data)),
        bus: Bus::default(),
        verbose: opts.print_logs || std::env::var("ROMACODE_PRINT_LOGS").as_deref() == Ok("1"),
        cwd,
        data_dir: data,
        host: host.clone(),
        port: bound.port(),
    });

    let password = Arc::new(password);
    let url = service_url(&host, bound.port());

    match opts.mode {
        Mode::Stdio => {
            // The first stdout line is the readiness handshake the client parses.
            println!("{}", json::to_string(&o(vec![("url", s(&url))])));
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
        Mode::Service => {
            write_registration(&hostname, bound.port(), &password)
                .map_err(|e| format!("failed to write the service registration: {e}"))?;
            println!("server listening on {url}");
            if generated {
                println!("server password {}", password);
            }
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
        Mode::Default => {
            println!("server listening on {url}");
            if generated {
                println!("server password {}", password);
            }
            let _ = std::io::Write::flush(&mut std::io::stdout());
        }
    }

    // SSE heartbeat
    {
        let app2 = app.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(15));
            app2.bus.raw(": ping\n\n");
        });
    }

    if opts.mode == Mode::Stdio {
        // The lease: the server lives exactly as long as the client's stdin handle.
        // The accept loop moves to a thread; EOF on stdin ends the process.
        let listener2 = listener;
        std::thread::spawn(move || accept_loop(listener2, app, password));
        wait_for_stdin_close();
        std::process::exit(0);
    }

    // Accept loop runs forever. SIGTERM/SIGINT terminate the process; a stale
    // registration file is self-healing (the next server overwrites it, and clients
    // treat an unanswerable registration as "no service").
    accept_loop(listener, app, password);
    Ok(())
}

/// The stdio lease: block until stdin ends or closes.
pub fn wait_for_stdin_close() {
    use std::io::Read;
    let mut stdin = std::io::stdin();
    let mut sink = Vec::new();
    let _ = stdin.read_to_end(&mut sink);
}
