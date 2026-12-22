//! Real MCP (Model Context Protocol) client support for the mini server.
//!
//! The server acts as an MCP **client**: it launches (stdio) or reaches
//! (remote HTTP) MCP servers, speaks JSON-RPC 2.0 with them, discovers their
//! tools (`tools/list`), proxies tool calls (`tools/call`) from the agent
//! loop, and keeps the registry that `GET /api/mcp` reports to the UI.
//!
//! Registry documents live in the config document under the `mcp` key and
//! follow the product's `romacode mcp add` shape:
//!
//! * `{"name": "fs", "type": "local", "command": ["npx", "-y", "@modelcontextprotocol/server-filesystem", "/tmp"],
//!    "environment": {"KEY": "v"}}`
//! * `{"name": "cloud", "type": "remote", "url": "https://host/mcp", "headers": {"Authorization": "..."}}`
//!
//! stdio framing is newline-delimited JSON (the MCP stdio transport). Remote
//! is the Streamable HTTP transport: one `POST` per message, responses either
//! a JSON body or an SSE stream, the `Mcp-Session-Id` response header echoed
//! back on later requests. Both transports are implemented with std only
//! (the remote one shells out to `curl`, the same egress path every other
//! provider call in this server already uses, keeping secrets out of argv).
//!
//! The agent can manage servers itself through the `mcp_list`, `mcp_add` and
//! `mcp_remove` tools, and call any discovered tool under its qualified name
//! `mcp_<server>_<tool>`.

#![allow(dead_code)]

use crate::httpd::Request;
use crate::json::{self, J};
use crate::{AppState, VERSION};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Protocol version we advertise in `initialize` (MCP 2024-11-05 baseline is
/// accepted by every server; newer servers negotiate down).
const PROTOCOL_VERSION: &str = "2024-11-05";
/// The `clientInfo.name` sent in `initialize`.
const CLIENT_NAME: &str = "romacode";
const INIT_TIMEOUT: Duration = Duration::from_secs(15);
const LIST_TIMEOUT: Duration = Duration::from_secs(15);
const CALL_TIMEOUT: Duration = Duration::from_secs(120);
/// One live MCP server connection (stdio child or remote URL).
pub struct Conn {
    pub kind: &'static str,
    /// stdio only: the child process; killed on disconnect.
    pub child: Option<Mutex<Child>>,
    /// stdio only: requests are written under this lock.
    pub stdin: Option<Mutex<ChildStdin>>,
    /// stdio only: the reader thread routes responses by id through here.
    pub pending: Arc<Mutex<HashMap<u64, Sender<J>>>>,
    /// Remote only: the `Mcp-Session-Id` the server assigned, if any.
    pub session: Mutex<Option<String>>,
    /// Remote only: request headers from the registry doc.
    pub headers: Vec<(String, String)>,
    /// Remote only: the endpoint URL.
    pub url: String,
    /// Where the process was started (cwd for stdio servers).
    pub directory: String,
    /// `initialize` result (serverInfo + capabilities), as received.
    pub server_info: J,
    /// The `tools/list` result: raw MCP tool docs `{name, description?, inputSchema}`.
    pub tools: Vec<J>,
    /// When the connection was established (epoch ms).
    pub connected_at: f64,
}

impl Drop for Conn {
    /// A dropped connection kills its stdio child: a replaced connection (reconnect) or a
    /// disconnected one must not leak a running server process.
    fn drop(&mut self) {
        if let Some(child) = &self.child {
            let _ = child.lock().unwrap_or_else(|p| p.into_inner()).kill();
            let _ = child.lock().unwrap_or_else(|p| p.into_inner()).wait();
        }
    }
}

/// Marks a server connecting until dropped. A handshake that panics (or the thread dying any
/// other way) must not leave the server in `pending` forever: the UI would show "Connecting"
/// with no event ever coming. Every exit path clears the flag; an unfinished drop records the
/// error and publishes the status so the row settles.
struct PendingGuard {
    state: Arc<AppState>,
    name: String,
    directory: String,
    /// Set once `open` returned, whatever the result.
    done: bool,
}

impl Drop for PendingGuard {
    fn drop(&mut self) {
        if self.done {
            return;
        }
        let mut manager = self.state.mcp.lock().unwrap_or_else(|p| p.into_inner());
        let was_pending = manager.pending.remove(&self.name);
        if was_pending && !manager.conns.contains_key(&self.name) {
            manager
                .errors
                .entry(self.name.clone())
                .or_insert_with(|| "connection interrupted before it settled".to_string());
            drop(manager);
            status_changed(&self.state, &self.name, &self.directory);
            eprintln!("[mcp] {} connect was interrupted", self.name);
        }
    }
}

/// All live connections plus the request id counter.
#[derive(Default)]
pub struct Manager {
    pub conns: HashMap<String, Arc<Conn>>,
    /// Servers whose boot connection attempt is still running.
    pub pending: std::collections::HashSet<String>,
    /// The last connection error per server (empty when never tried).
    pub errors: HashMap<String, String>,
    pub seq: u64,
}

impl Manager {
    pub fn next_id(&mut self) -> u64 {
        self.seq += 1;
        self.seq
    }
}

/// Per-call context the agent loop hands to tool execution.
pub struct ToolCx<'a> {
    pub state: &'a Arc<AppState>,
    pub session_id: &'a str,
    pub directory: &'a str,
}

// ------------------------------------------------------------------------------------------------- registry helpers

/// The config registry documents: `data.config["mcp"]`.
///
/// Two shapes land here: the array this server writes (`[{name, ...}]`) and the
/// `romacode.json` object shape the CLI's `mcp add` uses (`{"servers": {"name":
/// {...}}}` or a plain `{"name": {...}}` map). Object shapes are read as named
/// documents, so entries written out-of-band are still seen and connected.
pub fn registry(state: &AppState) -> Vec<J> {
    let value = state
        .store
        .data
        .lock()
        .unwrap()
        .config
        .get("mcp")
        .cloned();
    match value {
        Some(J::Arr(items)) => items,
        Some(J::Obj(pairs)) => {
            let entries = match pairs.iter().find(|(k, _)| k == "servers") {
                Some((_, J::Obj(servers))) => servers,
                _ => &pairs,
            };
            entries
                .iter()
                .filter(|(name, _)| name != "servers")
                .map(|(name, doc)| {
                    let mut doc = match doc {
                        J::Obj(_) => doc.clone(),
                        _ => J::Obj(vec![]),
                    };
                    if doc.get("name").is_none() {
                        doc.set("name", json::s(name));
                    }
                    doc
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

fn save_registry(state: &AppState, list: Vec<J>) {
    let mut data = state.store.data.lock().unwrap();
    data.config.set("mcp", J::Arr(list));
    drop(data);
    state.store.save();
}

pub fn registry_doc(state: &AppState, name: &str) -> Option<J> {
    registry(state).into_iter().find(|d| {
        d.get("name").and_then(|v| v.as_str()) == Some(name)
    })
}

/// Normalizes a registry doc to `(kind, command, environment, url, headers)`.
fn spec_of(
    doc: &J,
) -> Result<
    (
        &'static str,
        Vec<String>,
        Vec<(String, String)>,
        String,
        Vec<(String, String)>,
    ),
    String,
> {
    let kind = doc
        .get("type")
        .and_then(|v| v.as_str())
        .unwrap_or("local")
        .to_string();
    // `{"KEY": "value"}` objects become name/value pairs (numbers, booleans
        // and nested values are stringified the way JSON env settings are).
    let pairs = |v: Option<&J>| -> Vec<(String, String)> {
        match v {
            Some(J::Obj(entries)) => entries
                .iter()
                .map(|(k, v)| {
                    let val = match v {
                        J::Str(s) => s.clone(),
                        other => json::to_string(other),
                    };
                    (k.clone(), val)
                })
                .collect(),
            _ => Vec::new(),
        }
    };
    let command: Vec<String> = doc
        .get("command")
        .and_then(|v| v.as_arr())
        .map(|a| {
            a.iter()
                .filter_map(|e| e.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let environment = pairs(doc.get("environment"));
    let url = doc
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let headers = pairs(doc.get("headers"));
    if kind == "remote" || (!url.is_empty() && command.is_empty()) {
        if url.is_empty() {
            return Err("a remote MCP server needs a `url`".into());
        }
        Ok(("remote", Vec::new(), Vec::new(), url, headers))
    } else {
        if command.is_empty() {
            return Err("a local MCP server needs a `command` array".into());
        }
        Ok(("local", command, environment, String::new(), Vec::new()))
    }
}

/// A tool name usable by the model: every character outside `[A-Za-z0-9_-]`
/// becomes `_` (OpenAI function-name rule; Anthropic is the same shape).
pub fn sanitize(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The qualified name an MCP tool is offered under: `mcp_<server>_<tool>`.
pub fn qualified(server: &str, tool: &str) -> String {
    format!("mcp_{}_{}", sanitize(server), sanitize(tool))
}

/// Whether `name` is a currently-connected MCP tool the agent may call.
pub fn is_known_tool(state: &AppState, name: &str) -> bool {
    tool_index(state).iter().any(|(q, _, _, _)| q == name)
}

/// Every discovered tool as `(qualified, server, tool_doc, description)`.
pub fn tool_index(state: &AppState) -> Vec<(String, String, J, String)> {
    let manager = state.mcp.lock().unwrap();
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (server, conn) in &manager.conns {
        for tool in &conn.tools {
            let raw = tool.get("name").and_then(|v| v.as_str()).unwrap_or("");
            if raw.is_empty() {
                continue;
            }
            let q = qualified(server, raw);
            if !seen.insert(q.clone()) {
                continue;
            }
            let description = tool
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            out.push((q, server.clone(), tool.clone(), description));
        }
    }
    out
}

/// The OpenAI `tools` array of the built-ins plus every discovered MCP tool.
///
/// The MCP part is kept tight: every offered schema is prompt tokens on every
/// request, so over-long descriptions are trimmed and the same tool exposed by
/// two connected servers (same name, description and schema) is offered once —
/// duplicates only burn context and push the session toward its window.
pub fn merged_schemas(state: &AppState) -> J {
    let mut out = match crate::tools::schemas() {
        J::Arr(items) => items,
        _ => Vec::new(),
    };
    // Expose the pentest/engine ToolSet alongside built-ins and MCP tools. Previously
    // these existed only for internal planner/worker runners and the interactive LLM
    // was never given their schemas.
    for schema in crate::agent::tools::ToolSet::openai_schemas() {
        out.push(schema);
    }
    let mut seen_tools = std::collections::HashSet::new();
    for (qualified, server, tool, description) in tool_index(state) {
        let raw = tool.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let schema = tool.get("inputSchema").cloned().unwrap_or(J::Obj(vec![]));
        let description = trim_description(&description);
        let fingerprint = (raw.to_string(), description.clone(), json::to_string(&schema));
        if !seen_tools.insert(fingerprint) {
            continue;
        }
        let description = format!("{description} (MCP tool of server `{server}`)");
        out.push(json::o(vec![
            ("type", json::s("function")),
            (
                "function",
                json::o(vec![
                    ("name", json::s(&qualified)),
                    ("description", json::s(&description)),
                    ("parameters", schema),
                ]),
            ),
        ]));
    }
    J::Arr(out)
}

/// Longest MCP tool description (in bytes) offered to the model. Some servers
/// ship multi-page descriptions that would fill the context on their own.
const MAX_TOOL_DESCRIPTION_BYTES: usize = 600;

fn trim_description(description: &str) -> String {
    if description.len() <= MAX_TOOL_DESCRIPTION_BYTES {
        return description.to_string();
    }
    let mut end = MAX_TOOL_DESCRIPTION_BYTES;
    while !description.is_char_boundary(end) {
        end -= 1;
    }
    format!(
        "{}… [trimmed {} bytes]",
        &description[..end],
        description.len() - end
    )
}

// ------------------------------------------------------------------------------------------------- transports

fn status_changed(state: &AppState, server: &str, directory: &str) {
    // The envelope carries the location so the clients route the event to the
    // location's state; without it the TUI's MCP list never refreshes and a
    // server stays "Connecting" on screen after it settled.
    state.publish_located(
        "mcp.status.changed",
        json::o(vec![("server", json::s(server))]),
        directory,
    );
}

/// Spawns the stdio server process and returns the child plus its stdin.
fn spawn_local(
    command: &[String],
    environment: &[(String, String)],
    directory: &str,
) -> Result<(Child, ChildStdin, BufReader<std::process::ChildStdout>), String> {
    let (prog, args) = command.split_first().ok_or("empty command")?;
    let mut cmd = Command::new(prog);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    for (k, v) in environment {
        cmd.env(k, v);
    }
    if !directory.is_empty() {
        cmd.current_dir(directory);
    }
    let mut child = cmd.spawn().map_err(|e| format!("cannot start {prog:?}: {e}"))?;
    let stdin = child.stdin.take().ok_or("no stdin pipe")?;
    let stdout = child.stdout.take().ok_or("no stdout pipe")?;
    Ok((child, stdin, BufReader::new(stdout)))
}

/// The reader loop of a stdio connection: routes JSON-RPC responses to the
/// waiting caller by id, ignores notifications and server-initiated requests.
fn reader_loop(
    mut reader: BufReader<std::process::ChildStdout>,
    pending: Arc<Mutex<HashMap<u64, Sender<J>>>>,
) {
    loop {
        let mut line = String::new();
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return, // EOF: the child died or was killed
            Ok(_) => {}
        }
        let Ok(doc) = json::parse(line.trim()) else {
            continue;
        };
        let id = match doc.get("id").and_then(|v| v.as_f64()) {
            Some(id) if id >= 0.0 => id as u64,
            _ => continue, // notification or unparsable id
        };
        if doc.get("result").is_none() && doc.get("error").is_none() {
            continue;
        }
        let sender = pending.lock().unwrap().remove(&id);
        if let Some(sender) = sender {
            let _ = sender.send(doc);
        }
    }
}

fn send_request(
    conn: &Conn,
    id: u64,
    method: &str,
    params: J,
    timeout: Duration,
) -> Result<J, String> {
    match (&conn.stdin, conn.kind) {
        (Some(stdin), "local") => {
            let request = json::o(vec![
                ("jsonrpc", json::s("2.0")),
                ("id", json::n(id as f64)),
                ("method", json::s(method)),
                ("params", params),
            ]);
            let (tx, rx) = channel();
            conn.pending.lock().unwrap().insert(id, tx);
            {
                let mut pipe = stdin.lock().unwrap();
                if pipe
                    .write_all(json::to_string(&request).as_bytes())
                    .and_then(|_| pipe.write_all(b"\n"))
                    .and_then(|_| pipe.flush())
                    .is_err()
                {
                    conn.pending.lock().unwrap().remove(&id);
                    return Err("the MCP server closed its stdin".into());
                }
            }
            match rx.recv_timeout(timeout) {
                Ok(doc) => {
                    if let Some(error) = doc.get("error").filter(|e| !matches!(e, J::Null)) {
                        return Err(format!(
                            "{}: {}",
                            method,
                            error
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("JSON-RPC error")
                        ));
                    }
                    Ok(doc.get("result").cloned().unwrap_or(J::Obj(vec![])))
                }
                Err(_) => {
                    conn.pending.lock().unwrap().remove(&id);
                    Err(format!("{method} timed out after {}s", timeout.as_secs()))
                }
            }
        }
        _ => remote_request(conn, id, method, params, timeout),
    }
}

fn send_notification(conn: &Conn, method: &str, params: J) -> Result<(), String> {
    let note = json::o(vec![
        ("jsonrpc", json::s("2.0")),
        ("method", json::s(method)),
        ("params", params.clone()),
    ]);
    match (&conn.stdin, conn.kind) {
        (Some(stdin), "local") => {
            let mut pipe = stdin.lock().unwrap();
            pipe.write_all(json::to_string(&note).as_bytes())
                .and_then(|_| pipe.write_all(b"\n"))
                .and_then(|_| pipe.flush())
                .map_err(|_| "the MCP server closed its stdin".to_string())
        }
        _ => {
            remote_request(conn, 0, method, params, Duration::from_secs(15)).map(|_| ())
        }
    }
}

/// One Streamable-HTTP JSON-RPC round trip via `curl`. Headers go through the
/// `--config -` stdin channel so authorization secrets never appear in argv.
fn remote_request(
    conn: &Conn,
    id: u64,
    method: &str,
    params: J,
    timeout: Duration,
) -> Result<J, String> {
    let mut request = vec![
        ("jsonrpc", json::s("2.0")),
        ("method", json::s(method)),
        ("params", params),
    ];
    if id > 0 {
        request.push(("id", json::n(id as f64)));
    }
    let body = json::to_string(&json::obj_owned(
        request
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    ));
    let tmp = std::env::temp_dir().join(format!(
        "romacode-mcp-{}-{}.json",
        std::process::id(),
        id.max(1)
    ));
    std::fs::write(&tmp, body.as_bytes()).map_err(|e| format!("temp file: {e}"))?;

    let mut config = String::from("silent\nshow-error\nrequest = \"POST\"\n");
    config.push_str(&format!("url = \"{}\"\n", conn.url));
    config.push_str("header = \"Content-Type: application/json\"\n");
    config.push_str("header = \"Accept: application/json, text/event-stream\"\n");
    for (k, v) in &conn.headers {
        config.push_str(&format!("header = \"{}: {}\"\n", escape_config(k), escape_config(v)));
    }
    if let Some(session) = conn.session.lock().unwrap().clone() {
        config.push_str(&format!(
            "header = \"Mcp-Session-Id: {}\"\n",
            escape_config(&session)
        ));
    }
    config.push_str(&format!(
        "data-binary = \"@{}\"\nmax-time = {}\noutput = \"-\"\ndump-header = \"{}\"\n",
        tmp.display(),
        timeout.as_secs().max(1),
        tmp.with_extension("hdr").display()
    ));

    let mut child = Command::new("curl")
        .args(["--config", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("curl: {e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(config.as_bytes());
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("curl: {e}"))?;
    let _ = std::fs::remove_file(&tmp);
    if !out.status.success() {
        return Err(format!("curl exited with {}", out.status));
    }
    let headers = std::fs::read_to_string(tmp.with_extension("hdr")).unwrap_or_default();
    let _ = std::fs::remove_file(tmp.with_extension("hdr"));
    // Session tracking: the server may assign an Mcp-Session-Id.
    for line in headers.lines() {
        if let Some(value) = line
            .split_once(':')
            .filter(|(k, _)| k.eq_ignore_ascii_case("mcp-session-id"))
            .map(|(_, v)| v.trim().to_string())
        {
            *conn.session.lock().unwrap() = Some(value);
        }
    }
    let status = headers
        .lines()
        .find(|l| l.starts_with("HTTP/"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse::<u16>().ok())
        .unwrap_or(200);
    if !(200..300).contains(&status) {
        return Err(format!("{} answered HTTP {}", method, status));
    }
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    parse_remote_reply(&text, id, method)
}

fn escape_config(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Remote replies arrive either as one JSON document or as an SSE stream
/// (`event: message` + `data: {...}` lines).
fn parse_remote_reply(text: &str, id: u64, method: &str) -> Result<J, String> {
    let trimmed = text.trim_start();
    if trimmed.starts_with('{') {
        let doc = json::parse(trimmed)
            .map_err(|_| format!("{method}: unparsable JSON reply"))?;
        return finish_reply(&doc, method);
    }
    for line in text.lines() {
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        let data = data.trim();
        if data.is_empty() || data == "[DONE]" {
            continue;
        }
        if let Ok(doc) = json::parse(data) {
            if doc.get("id").and_then(|v| v.as_f64()).is_some_and(|v| v as u64 == id) || id == 0 {
                return finish_reply(&doc, method);
            }
        }
    }
    Err(format!("{method}: no reply in the HTTP stream"))
}

fn finish_reply(doc: &J, method: &str) -> Result<J, String> {
    if let Some(error) = doc.get("error").filter(|e| !matches!(e, J::Null)) {
        return Err(format!(
            "{}: {}",
            method,
            error
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("JSON-RPC error")
        ));
    }
    Ok(doc.get("result").cloned().unwrap_or(J::Obj(vec![])))
}

// ------------------------------------------------------------------------------------------------- lifecycle

/// Opens a connection to `doc`'s server: spawn/dial, `initialize`, `notifications/initialized`,
/// `tools/list`. Returns the ready `Conn`.
pub fn open(doc: &J, directory: &str) -> Result<Conn, String> {
    let (kind, command, environment, url, headers) = spec_of(doc)?;
    let mut conn = match kind {
        "local" => {
            let (child, stdin, reader) = spawn_local(&command, &environment, directory)?;
            let pending: Arc<Mutex<HashMap<u64, Sender<J>>>> = Arc::default();
            std::thread::Builder::new()
                .name("mcp-reader".into())
                .spawn({
                    let pending = Arc::clone(&pending);
                    move || reader_loop(reader, pending)
                })
                .map_err(|e| format!("reader thread: {e}"))?;
            Conn {
                kind: "local",
                child: Some(Mutex::new(child)),
                stdin: Some(Mutex::new(stdin)),
                pending,
                session: Mutex::new(None),
                headers: Vec::new(),
                url: String::new(),
                directory: directory.to_string(),
                server_info: J::Obj(vec![]),
                tools: Vec::new(),
                connected_at: json::now_ms(),
            }
        }
        _ => Conn {
            kind: "remote",
            child: None,
            stdin: None,
            pending: Arc::default(),
            session: Mutex::new(None),
            headers,
            url,
            directory: directory.to_string(),
            server_info: J::Obj(vec![]),
            tools: Vec::new(),
            connected_at: json::now_ms(),
        },
    };
    // MCP handshake.
    let result = send_request(
        &conn,
        1,
        "initialize",
        json::o(vec![
            ("protocolVersion", json::s(PROTOCOL_VERSION)),
            ("capabilities", json::o(vec![])),
            (
                "clientInfo",
                json::o(vec![
                    ("name", json::s(CLIENT_NAME)),
                    ("version", json::s(VERSION)),
                ]),
            ),
        ]),
        INIT_TIMEOUT,
    )?;
    conn.server_info = result;
    send_notification(&conn, "notifications/initialized", json::o(vec![]))?;
    let listing = send_request(&conn, 2, "tools/list", json::o(vec![]), LIST_TIMEOUT)?;
    conn.tools = listing
        .get("tools")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default();
    Ok(conn)
}

/// Connects (or reconnects) `name` from its registry doc and reports the new
/// status to the feed. Returns the error text on failure (the registry entry
/// stays; the server shows as failed). Blocks for the handshake (bounded by
/// the init/list timeouts) — the HTTP handlers use [`connect_background`] so a
/// slow server does not hold the request, the agent's `mcp_add` uses this.
pub fn connect(state: &Arc<AppState>, name: &str, directory: &str) -> Result<(), String> {
    let Some(doc) = registry_doc(state, name) else {
        return Err(format!("MCP server {name:?} is not configured"));
    };
    {
        let mut manager = state.mcp.lock().unwrap();
        if manager.pending.contains(name) {
            // One handshake at a time: a second attempt here would spawn a second
            // stdio child whose connection then silently replaces the first's.
            return Err(format!("MCP server {name} is already connecting"));
        }
        manager.errors.remove(name);
        manager.pending.insert(name.to_string());
    }
    status_changed(state, name, directory);
    let mut guard = PendingGuard {
        state: Arc::clone(state),
        name: name.to_string(),
        directory: directory.to_string(),
        done: false,
    };
    let result = open(&doc, directory);
    guard.done = true;
    state.mcp.lock().unwrap().pending.remove(name);
    match result {
        Ok(conn) => {
            let tools = conn.tools.len();
            {
                let mut manager = state.mcp.lock().unwrap();
                // A reconnect replaces the old connection: dropping it kills the
                // old stdio child (Conn::drop), so no process is left behind.
                if let Some(old) = manager.conns.insert(name.to_string(), Arc::new(conn)) {
                    drop(old);
                }
            }
            status_changed(state, name, directory);
            eprintln!("[mcp] {name} connected ({tools} tools)");
            Ok(())
        }
        Err(why) => {
            state
                .mcp
                .lock()
                .unwrap()
                .errors
                .insert(name.to_string(), why.clone());
            status_changed(state, name, directory);
            eprintln!("[mcp] {name} failed: {why}");
            Err(why)
        }
    }
}

/// Fires the connection on its own thread and returns at once. The registry
/// entry is already saved, so the UI sees the server as `pending`
/// ("Connecting") and the `mcp.status.changed` event flips the row when the
/// handshake settles — a cold `npx` download or a slow remote no longer holds
/// an HTTP request for half a minute.
pub fn connect_background(state: &Arc<AppState>, name: &str, directory: &str) {
    let (state, name, directory) =
        (Arc::clone(state), name.to_string(), directory.to_string());
    let _ = std::thread::Builder::new()
        .name(format!("mcp-connect-{name}"))
        .spawn(move || {
            if let Err(why) = connect(&state, &name, &directory) {
                eprintln!("[mcp] {name} connect failed: {why}");
            }
        });
}

fn disconnect_quiet(state: &AppState, name: &str, directory: &str) {
    let removed = state.mcp.lock().unwrap().conns.remove(name);
    if removed.is_some() {
        // Dropping the connection kills the stdio child (Conn::drop).
        drop(removed);
        status_changed(state, name, directory);
    }
}

/// Disconnects `name` and reports it (the registry entry is kept by the caller's choice).
pub fn disconnect(state: &AppState, name: &str, directory: &str) {
    disconnect_quiet(state, name, directory);
}

/// Boots every configured server in the background (called once at startup).
/// The working directory of a stdio server is the server process's own cwd;
/// sessions that add servers later pass their directory instead.
pub fn autostart(state: &Arc<AppState>) {
    let names: Vec<String> = registry(state)
        .iter()
        .filter_map(|doc| doc.get("name").and_then(|v| v.as_str()).map(String::from))
        .collect();
    let dir = std::env::current_dir()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    for name in names {
        connect_background(state, &name, &dir);
    }
}

/// The status document of one server, in the wire shape the client's
/// `McpServer` type parses: `{name, status: {status: "connected"|...}}`.
pub fn status_doc(state: &AppState, name: &str, doc: Option<&J>) -> J {
    let manager = state.mcp.lock().unwrap();
    let (live, pending) = (
        manager.conns.contains_key(name),
        manager.pending.contains(name),
    );
    let error = manager.errors.get(name).cloned();
    drop(manager);
    let state_label = if live {
        "connected"
    } else if pending {
        "pending"
    } else {
        "failed"
    };
    let mut status = json::o(vec![("status", json::s(state_label))]);
    if let Some(error) = error.filter(|_| !live && !pending) {
        status.set("error", json::s(error));
    }
    let mut out = json::o(vec![("name", json::s(name)), ("status", status)]);
    let title = doc
        .and_then(|d| d.get("command"))
        .and_then(|v| v.as_arr())
        .and_then(|a| a.first())
        .and_then(|v| v.as_str())
        .map(String::from)
        .or_else(|| {
            doc.and_then(|d| d.get("url"))
                .and_then(|v| v.as_str())
                .map(String::from)
        });
    if let Some(title) = title {
        out.set("title", json::s(title));
    }
    out
}

/// Every configured server's status document, registry order preserved.
pub fn status_docs(state: &AppState) -> Vec<J> {
    registry(state)
        .iter()
        .filter_map(|doc| {
            let name = doc.get("name").and_then(|v| v.as_str())?;
            Some(status_doc(state, name, Some(doc)))
        })
        .collect()
}

/// Calls one MCP tool (`tools/call`) and returns its text content joined.
pub fn call_tool(
    state: &AppState,
    server: &str,
    tool: &str,
    arguments: J,
) -> Result<String, String> {
    let conn = {
        let manager = state.mcp.lock().unwrap();
        manager
            .conns
            .get(server)
            .cloned()
            .ok_or_else(|| format!("MCP server {server:?} is not connected"))?
    };
    let id = {
        let mut manager = state.mcp.lock().unwrap();
        manager.next_id()
    };
    let result = send_request(
        &conn,
        id,
        "tools/call",
        json::o(vec![
            ("name", json::s(tool)),
            ("arguments", arguments),
        ]),
        CALL_TIMEOUT,
    )?;
    let mut text = String::new();
    if let Some(items) = result.get("content").and_then(|v| v.as_arr()) {
        for item in items {
            if item.get("type").and_then(|v| v.as_str()) == Some("text") {
                if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(t);
                }
            }
        }
    }
    if result.get("isError").and_then(|v| match v {
        J::Bool(b) => Some(*b),
        _ => None,
    }) == Some(true)
    {
        return Err(if text.is_empty() {
            "the tool reported an error".to_string()
        } else {
            text
        });
    }
    Ok(text)
}

/// List a connected server's resources (`resources/list`). Returns the raw
/// resource docs ({uri, name, description?, mimeType?}) — empty when the
/// server advertises none.
pub fn list_resources(state: &AppState, server: &str) -> Result<Vec<J>, String> {
    let conn = {
        let manager = state.mcp.lock().unwrap();
        manager
            .conns
            .get(server)
            .cloned()
            .ok_or_else(|| format!("MCP server {server:?} is not connected"))?
    };
    let id = {
        let mut manager = state.mcp.lock().unwrap();
        manager.next_id()
    };
    let result = send_request(&conn, id, "resources/list", J::Obj(vec![]), CALL_TIMEOUT)?;
    Ok(result
        .get("resources")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default())
}

/// Read one resource (`resources/read`): returns the contents array
/// ({uri, mimeType?, text? | blob?}).
pub fn read_resource(state: &AppState, server: &str, uri: &str) -> Result<J, String> {
    let conn = {
        let manager = state.mcp.lock().unwrap();
        manager
            .conns
            .get(server)
            .cloned()
            .ok_or_else(|| format!("MCP server {server:?} is not connected"))?
    };
    let id = {
        let mut manager = state.mcp.lock().unwrap();
        manager.next_id()
    };
    send_request(
        &conn,
        id,
        "resources/read",
        json::o(vec![("uri", json::s(uri))]),
        CALL_TIMEOUT,
    )
}

// ------------------------------------------------------------------------------------------------- agent tools

fn registry_entry_from_input(call: &crate::tools::Call) -> Result<(String, J), String> {
    let name = call
        .input
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if name.is_empty() {
        return Err("`name` is required".into());
    }
    if name.len() > 64 || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("`name` must be 1-64 characters of letters, digits, `-` or `_`".into());
    }
    let command: Vec<J> = call
        .input
        .get("command")
        .and_then(|v| v.as_arr())
        .map(|a| a.to_vec())
        .unwrap_or_default();
    let url = call
        .input
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    let environment = call.input.get("environment").cloned().unwrap_or(J::Obj(vec![]));
    let headers = call.input.get("headers").cloned().unwrap_or(J::Obj(vec![]));
    let mut doc = json::o(vec![("name", json::s(&name))]);
    if !command.is_empty() {
        let items: Vec<String> = command
            .iter()
            .filter_map(|e| e.as_str().map(String::from))
            .collect();
        if items.len() != command.len() {
            return Err("`command` must be an array of strings".into());
        }
        if items.iter().any(|s| s.trim().is_empty()) {
            return Err("`command` entries must not be empty".into());
        }
        doc.set("type", json::s("local"));
        doc.set("command", J::Arr(items.iter().map(|s| json::s(s)).collect()));
        if matches!(environment, J::Obj(_)) {
            doc.set("environment", environment);
        }
    } else if !url.is_empty() {
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err("`url` must be an http(s) endpoint".into());
        }
        doc.set("type", json::s("remote"));
        doc.set("url", json::s(&url));
        if matches!(headers, J::Obj(_)) {
            doc.set("headers", headers);
        }
    } else {
        return Err(
            "give either `command` (array of strings, a local stdio server) or `url` (a remote MCP endpoint)"
                .into(),
        );
    }
    Ok((name, doc))
}

fn server_summary(state: &AppState, name: &str) -> String {
    let manager = state.mcp.lock().unwrap();
    match manager.conns.get(name) {
        Some(conn) => {
            let tools: Vec<String> = conn
                .tools
                .iter()
                .filter_map(|t| t.get("name").and_then(|v| v.as_str()))
                .map(|t| qualified(name, t))
                .collect();
            let info = conn
                .server_info
                .get("serverInfo")
                .map(|info| {
                    format!(
                        " ({} {})",
                        info.get("name").and_then(|v| v.as_str()).unwrap_or("?"),
                        info.get("version").and_then(|v| v.as_str()).unwrap_or("")
                    )
                })
                .unwrap_or_default();
            format!(
                "\"{name}\" connected{info} with {} tool(s): {}",
                tools.len(),
                if tools.is_empty() {
                    "(none)".to_string()
                } else {
                    tools.join(", ")
                }
            )
        }
        None => format!("\"{name}\" NOT connected"),
    }
}

/// `mcp_list`: every configured server with its live status and tools.
pub fn tool_list(cx: &ToolCx) -> Result<String, String> {
    let registry = registry(cx.state);
    if registry.is_empty() {
        return Ok("No MCP servers are configured. Add one with mcp_add.".into());
    }
    let mut out = String::new();
    for doc in &registry {
        let name = doc.get("name").and_then(|v| v.as_str()).unwrap_or("?");
        let kind = doc
            .get("type")
            .and_then(|v| v.as_str())
            .unwrap_or("local");
        let target = doc
            .get("command")
            .and_then(|v| v.as_arr())
            .map(|a| {
                a.iter()
                    .filter_map(|e| e.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_default();
        let target = if target.is_empty() {
            doc.get("url").and_then(|v| v.as_str()).unwrap_or("").to_string()
        } else {
            target
        };
        out.push_str(&format!(
            "- {name} ({kind}): {target} — {}\n",
            server_summary(cx.state, name)
        ));
    }
    Ok(out)
}

/// `mcp_add`: registers a server in the config registry, connects to it for
/// real and reports its discovered tools.
pub fn tool_add(cx: &ToolCx, call: &crate::tools::Call) -> Result<String, String> {
    let (name, doc) = registry_entry_from_input(call)?;
    {
        let mut list = registry(cx.state);
        list.retain(|d| d.get("name").and_then(|v| v.as_str()) != Some(&name));
        list.push(doc.clone());
        save_registry(cx.state, list);
    }
    match connect(cx.state, &name, cx.directory) {
        Ok(()) => Ok(format!(
            "MCP server {} added and connected: {}",
            name,
            server_summary(cx.state, &name)
        )),
        Err(why) => Err(format!(
            "MCP server {name} was added to the registry but failed to connect: {why}"
        )),
    }
}

/// `mcp_remove`: disconnects a server and drops it from the registry.
pub fn tool_remove(cx: &ToolCx, call: &crate::tools::Call) -> Result<String, String> {
    let name = call
        .input
        .get("name")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if name.is_empty() {
        return Err("`name` is required".into());
    }
    let mut list = registry(cx.state);
    let before = list.len();
    list.retain(|d| d.get("name").and_then(|v| v.as_str()) != Some(&name));
    if list.len() == before {
        return Err(format!("no MCP server named {name:?} is configured"));
    }
    save_registry(cx.state, list);
    disconnect(cx.state, &name, cx.directory);
    Ok(format!("MCP server {name} removed and disconnected."))
}

/// Dispatches a qualified `mcp_<server>_<tool>` call from the model.
pub fn tool_call(cx: &ToolCx, call: &crate::tools::Call) -> Result<String, String> {
    let index = tool_index(cx.state);
    let (_, server, tool, _) = index
        .iter()
        .find(|(q, _, _, _)| *q == call.name)
        .ok_or_else(|| format!("no connected MCP tool named {:?}", call.name))?;
    let raw = tool.get("name").and_then(|v| v.as_str()).unwrap_or("");
    call_tool(cx.state, server, raw, call.input.clone())
}

// ------------------------------------------------------------------------------------------------- HTTP handlers

/// `POST /api/mcp/:server` / `PUT /api/experimental/mcp/:server`: upsert the
/// registry entry and connect it live. The handshake runs on its own thread:
/// the request returns at once, the row shows "Connecting" and the
/// `mcp.status.changed` event settles it when the server is up.
pub fn handle_add(state: &Arc<AppState>, server: &str, req: &Request, directory: &str) -> Result<(), String> {
    let body = req.body_json().unwrap_or(J::Obj(vec![]));
    let mut doc = body;
    doc.set("name", json::s(server));
    let call = crate::tools::Call {
        id: String::new(),
        name: "mcp_add".into(),
        input: doc.clone(),
    };
    let cx = ToolCx {
        state,
        session_id: "",
        directory,
    };
    let (_name, entry) = registry_entry_from_input(&call)?;
    let mut list = registry(state);
    list.retain(|d| d.get("name").and_then(|v| v.as_str()) != Some(&server));
    list.push(entry);
    save_registry(state, list);
    connect_background(state, server, directory);
    Ok(())
}

/// `DELETE /api/mcp/:server` / `DELETE /api/experimental/mcp/:server`.
pub fn handle_remove(state: &Arc<AppState>, server: &str, directory: &str) -> Result<(), String> {
    let mut list = registry(state);
    let before = list.len();
    list.retain(|d| d.get("name").and_then(|v| v.as_str()) != Some(&server));
    if list.len() == before {
        return Err(format!("MCP server not found: {server}"));
    }
    save_registry(state, list);
    disconnect(state, server, directory);
    Ok(())
}
