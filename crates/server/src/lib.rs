//! Rust counterpart of the crate root of `romacode/packages/server`.
//! Romacode server mini: packages/server's 63 modules rewritten as a
//! standalone, runnable, std-only Rust mini server. Same file names, same
//! folder layout, same wire contract (`/api` routes, JSON shapes, SSE feed,
//! basic auth), real logic for sessions/messages/fs/blob/shell/config/space,
//! an embedded persistent PTY daemon (real kernel ptys, RFC 6455 WebSocket
//! attach, replay), the browser tunnel + machine-link pairing + voice SDP
//! signaling, and the roma engine layer served from the same listener.

#![allow(
    dead_code,
    unused_variables,
    unused_imports,
    non_upper_case_globals,
    non_snake_case
)]

// The engine layer (`srv/`) keeps its original `romacode_server::…` links;
// this makes the crate's own root reachable under that name, so the moved
// files compile unchanged.
extern crate self as romacode_server;

pub mod httpd;
pub mod json;
pub mod store;
pub mod rtools_catalog;
pub mod skills;
pub mod pentest;
pub mod tools;
pub mod tools_extra;

#[path = "api/mod.rs"]
pub mod api;
#[path = "content-headers.rs"]
pub mod content_headers;
#[path = "cors.rs"]
pub mod cors;
pub mod compaction;
pub mod context;
pub mod memory;
pub mod models;
#[path = "event-feed.rs"]
pub mod event_feed;
#[path = "fetch.rs"]
pub mod fetch;
#[path = "handlers.rs"]
pub mod handlers;
#[path = "lifecycle.rs"]
pub mod lifecycle;
#[path = "location.rs"]
pub mod location;
#[path = "media-uri.rs"]
pub mod media_uri;
#[path = "mcp.rs"]
pub mod mcp;
#[path = "options.rs"]
pub mod options;
#[path = "process.rs"]
pub mod process;
#[path = "provider.rs"]
pub mod provider;
#[path = "refusal.rs"]
pub mod refusal;
#[path = "range.rs"]
pub mod range;
#[path = "request-site.rs"]
pub mod request_site;
#[path = "request-tracing.rs"]
pub mod request_tracing;
#[path = "routes.rs"]
pub mod routes;
#[path = "server-info.rs"]
pub mod server_info;
#[path = "service-status.rs"]
pub mod service_status;
#[path = "space-store.rs"]
pub mod space_store;
#[path = "workerd.rs"]
pub mod workerd;
#[path = "workerd-machine-link.rs"]
pub mod workerd_machine_link;

pub mod middleware {
    #[path = "defect-response.rs"]
    pub mod defect_response;
    #[path = "form-location.rs"]
    pub mod form_location;
    #[path = "schema-error.rs"]
    pub mod schema_error;
    #[path = "session-location.rs"]
    pub mod session_location;
}

/// All 39 handler modules + the experimental subtree, anchored to the
/// `handlers/` directory (file names match packages/server exactly).
#[path = "handlers"]
pub mod handlers_mods {
    pub mod agent;
    pub mod artifact;
    pub mod automation;
    #[path = "ops-extra.rs"]
    pub mod ops_extra;
    pub mod blob;
    pub mod command;
    pub mod config;
    pub mod debug;
    pub mod event;
    pub mod experimental {
        #[path = "browser-tunnel.rs"]
        pub mod browser_tunnel;
    }
    pub mod flag;
    pub mod form;
    pub mod fs;
    pub mod generate;
    pub mod integration;
    pub mod job;
    pub mod location;
    pub mod machine;
    pub mod mcp;
    pub mod media;
    pub mod message;
    pub mod migration;
    pub mod model;
    pub mod permission;
    pub mod plugin;
    pub mod project;
    pub mod provider;
    pub mod push;
    pub mod reference;
    pub mod rpc;
    pub mod rtools;
    pub mod server;
    pub mod session;
    #[path = "session-error.rs"]
    pub mod session_error;
    pub mod shell;
    pub mod skill;
    pub mod space;
    pub mod usage;
    pub mod vcs;
    pub mod voice;
    pub mod websearch;
    pub mod worktree;
}

use json::J;
use std::collections::HashMap;
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

/// The version `--version` and `/api/info` report. The client reports `ROMACODE_VERSION` (or `local`) the same way, and
/// a differing version makes it warn or restart the service.
pub const VERSION: &str = match option_env!("ROMACODE_VERSION") {
    Some(version) => version,
    None => "local",
};

/// `serve` modes from the CLI (`romacode serve --service` / `--stdio`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Mode {
    /// Foreground listener (default).
    #[default]
    Listener,
    /// `--service`: registers `<state>/service.json` (mode 0600) so the
    /// client can discover the running server.
    Service,
    /// `--stdio`: private server (no discovery file is written).
    Stdio,
}

/// The `run` options the CLI passes (`commands/serve.rs`).
#[derive(Debug, Clone, Default)]
pub struct ServeOptions {
    pub mode: Mode,
    pub hostname: Option<String>,
    pub port: Option<u16>,
    /// Kept for wire compatibility; the mini server logs on stderr.
    pub print_logs: bool,
}

/// `romacode_server::run(ServeOptions { .. })`: the CLI's in-process server
/// entry (`romacode serve`). Builds the CLI args and runs the same listener.
pub fn run(options: ServeOptions) -> Result<(), String> {
    let mut args: Vec<String> = Vec::new();
    if let Some(h) = &options.hostname {
        args.push("--hostname".into());
        args.push(h.clone());
    }
    if let Some(p) = options.port {
        args.push("--port".into());
        args.push(p.to_string());
    }
    match options.mode {
        Mode::Service => std::env::set_var("ROMACODE_SERVICE_MODE", "1"),
        Mode::Stdio => std::env::set_var("ROMACODE_SERVICE_MODE", "stdio"),
        Mode::Listener => {}
    }
    serve_from_cli_args(args)
}

/// The registration document (`crates/local/src/registration.rs`): `{url, pid, version, password?}`.
fn register_text(url: &str, version: &str, password: Option<&str>) -> String {
    let mut pairs = vec![
        ("url".to_string(), json::s(url)),
        ("pid".to_string(), json::n(std::process::id() as f64)),
        ("version".to_string(), json::s(version)),
    ];
    if let Some(password) = password {
        pairs.push(("password".to_string(), json::s(password)));
    }
    json::to_string(&json::obj_owned(pairs))
}

/// Shared server state (the Effect service graph stand-in: Database.node,
/// Bus.node, EventLogger.node, SpaceStore.node... collapsed into one struct).
pub struct AppState {
    pub store: store::Store,
    pub status: service_status::Status,
    pub feed: event_feed::EventFeed,
    pub options: options::ServerOptions,
    pub started_at: f64,
    /// sessionID -> interrupt flag for the running agent loop.
    pub running: Mutex<HashMap<String, Arc<AtomicBool>>>,
    /// sessionID -> the model-native context state (generation, where the current generation
    /// starts in the message list, the resolved window, the last meter reading).
    pub contexts: Mutex<HashMap<String, context::SessionContext>>,
    /// sessionID -> the session working memory the memory agent keeps for compactions.
    pub working_memory: Mutex<HashMap<String, memory::WorkingMemory>>,
    /// sessionID -> a `/compact` waiting for the running loop's next step.
    pub compaction_requests: context::CompactionRequests,
    /// sessionID -> abort handle of the in-flight provider request; the interrupt handler kills the request.
    pub inflight: Mutex<HashMap<String, Arc<fetch::Aborter>>>,
    /// generate.video jobs: id -> job doc.
    pub jobs: Mutex<HashMap<String, J>>,
    /// shell runs: id -> captured output.
    pub shells: Mutex<HashMap<String, J>>,
    /// instruction entries by session.
    pub versions: Mutex<Vec<String>>,
    /// Live MCP (Model Context Protocol) server connections.
    pub mcp: Mutex<mcp::Manager>,
    /// The roma engine layer (`srv/`): the engine `Server`, built at boot.
    pub roma: Mutex<Option<Arc<srv::Server>>>,
    /// The casino group state (api/ folder): tables, wallets, the
    /// double-entry ledger, idempotency, session tokens.
    pub casino: Mutex<api::casino::CasinoState>,
    /// The persistent PTY daemon registry (sessions outlive connections).
    pub ptys: Mutex<api::ptyd::PtyRegistry>,
    /// Background shell runs (long-running commands outlive the request).
    pub bgshells: Mutex<HashMap<String, Arc<api::shellbg::BgShell>>>,
}

impl AppState {
    pub fn new(opts: options::ServerOptions) -> Arc<AppState> {
        let dir = store::Store::resolve_dir();
        let state = Arc::new(AppState {
            store: store::Store::open(dir),
            status: service_status::Status::make(),
            feed: event_feed::EventFeed::new(),
            options: opts,
            started_at: json::now_ms(),
            running: Mutex::new(HashMap::new()),
            contexts: Mutex::new(HashMap::new()),
            working_memory: Mutex::new(HashMap::new()),
            compaction_requests: Mutex::new(HashMap::new()),
            inflight: Mutex::new(HashMap::new()),
            jobs: Mutex::new(HashMap::new()),
            shells: Mutex::new(HashMap::new()),
            versions: Mutex::new(Vec::new()),
            mcp: Mutex::new(mcp::Manager::default()),
            roma: Mutex::new(None),
            casino: Mutex::new(api::casino::CasinoState::new()),
            ptys: Mutex::new(api::ptyd::PtyRegistry::default()),
            bgshells: Mutex::new(HashMap::new()),
        });
        mcp::autostart(&state);
        memory::start(&state);
        // the casino group: seed the lobby, load persisted wallets/ledger,
        // start the hourly reconciliation job
        api::casino_http::boot(&state);
        // The engine layer: one `Server` per app state, built after the state
        // exists because it holds a handle back to it.
        *state.roma.lock().unwrap() = Some(Arc::new(srv::Server::new(state.clone())));
        state
    }

    /// Publish one event to the feed and (best-effort) persist nothing —
    /// events are volatile by contract.
    pub fn publish(&self, type_: &str, data: J) {
        self.feed.publish(&event_feed::Event::plain(
            event_feed::Event::create(),
            type_.to_string(),
            json::to_string(&data),
        ));
    }

    /// Publish one event stamped with the location it belongs to: the SSE
    /// envelope carries `location: {directory}`, which is what the clients'
    /// typed event decoders route on (mcp.status.changed and friends).
    pub fn publish_located(&self, type_: &str, data: J, directory: &str) {
        self.feed.publish(&event_feed::Event {
            id: event_feed::Event::create(),
            type_: type_.to_string(),
            data: json::to_string(&data),
            location: (!directory.is_empty()).then(|| directory.to_string()),
        });
    }
}

/// `serve_from_cli_args` — the binary entry (`packages/cli-rs/crates/server`
/// exposes the same name for its main.rs shim). Binds the listener, boots
/// the application scope, then serves requests until killed.
pub fn serve_from_cli_args(args: Vec<String>) -> Result<(), String> {
    std::panic::set_hook(Box::new(|info| {
        eprintln!("panic: {}", info);
    }));
    // CLI conveniences: --help / --version (the shim prints and exits)
    for a in &args {
        if a == "--help" || a == "-h" {
            println!("romacode-server: the romacode API server (pure Rust, std-only)\n\nUSAGE:\n    romacode-server [OPTIONS]\n\nOPTIONS:\n    --port <N>         listen port (0/absent scans upward from 4096)\n    --hostname <HOST>  bind address (default 127.0.0.1)\n    --password <PW>    basic-auth password (else ROMACODE_PASSWORD)\n    --cors <ORIGIN>    extra allowed CORS origin (repeatable)\n    --config-dir <DIR> config directory\n    --version          print version\n    --help             print this help");
            std::process::exit(0);
        }
        if a == "--version" || a == "-V" {
            println!("{VERSION}");
            std::process::exit(0);
        }
    }
    // `serve --service` / `serve --stdio` (the client spawns these verbatim)
    let mut service_mode = "";
    let mut it = args.iter().peekable();
    while let Some(a) = it.next() {
        if a == "serve" {
            continue;
        }
        if a == "--service" {
            service_mode = "1";
        }
        if a == "--stdio" {
            service_mode = "stdio";
        }
        let _ = it.peek();
    }
    if !service_mode.is_empty() {
        std::env::set_var("ROMACODE_SERVICE_MODE", service_mode);
    }
    let opts = options::ServerOptions::from_cli_and_env(&args);
    let hostname = opts
        .listener
        .hostname
        .clone()
        .unwrap_or_else(|| "127.0.0.1".to_string());
    let explicit = opts.listener.port.filter(|p| *p != 0);
    let mode = std::env::var("ROMACODE_SERVICE_MODE").unwrap_or_default();
    let bound = match (mode.as_str(), explicit) {
        // a private server takes any free port, so it cannot collide with the service or another client's server
        ("stdio", None) => TcpListener::bind((hostname.as_str(), 0)),
        // the shared channels prefer 0xC0DE; any other channel, or a busy 0xC0DE, takes a free port
        ("1", None) => match lifecycle::shared(&lifecycle::channel())
            .then(|| TcpListener::bind((hostname.as_str(), lifecycle::SERVICE_PORT)))
        {
            Some(Ok(l)) => Ok(l),
            _ => TcpListener::bind((hostname.as_str(), 0)),
        },
        _ => process::bind_listener(&hostname, opts.listener.port),
    };
    let listener = match bound {
        Ok(l) => l,
        Err(e) => {
            return Err(format!("failed to bind {}: {}", hostname, e));
        }
    };
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    // publish the bound endpoint for handlers/server.rs (server.info urls)
    std::env::set_var("ROMACODE_SERVER_PORT", port.to_string());
    let urls = server_info::connection_urls(&hostname, port);
    let urls_all = urls.join(",");
    std::env::set_var("ROMACODE_SERVER_URLS", &urls_all);
    let state = AppState::new(opts.clone());
    let version = opts
        .app
        .app_version
        .clone()
        .unwrap_or_else(|| VERSION.to_string());

    // boot sequence: automation + search-build forks, status transitions
    state.status.ready();
    // --service mode: register the discovery file (<state>/service.json)
    if std::env::var("ROMACODE_SERVICE_MODE").as_deref() == Ok("1") {
        let url = urls
            .first()
            .cloned()
            .unwrap_or_else(|| format!("http://{}:{}", hostname, port));
        // no password unless one was configured: the server is open by default
        let password = std::env::var("ROMACODE_PASSWORD")
            .ok()
            .filter(|p| !p.is_empty());
        let file =
            lifecycle::state_dir().join(lifecycle::registration_filename(&lifecycle::channel()));
        let text = register_text(&url, &version, password.as_deref());
        match lifecycle::claim(&file, &text, std::process::id()) {
            Ok(lifecycle::Claim::Won) => {
                eprintln!("service registered: {}", file.to_string_lossy());
                lifecycle::install_shutdown(file, state.clone());
            }
            // the client reads a clean exit as "another contender won"
            Ok(lifecycle::Claim::Lost(pid)) => {
                eprintln!("romacode-server: the service is already running (pid {pid}); exiting");
                return Ok(());
            }
            Err(e) => {
                return Err(format!(
                    "cannot write the service registration {}: {e}",
                    file.display()
                ))
            }
        }
    }
    let urls_print = urls.join(", ");
    eprintln!(
        "romacode-server {} listening on http://{}:{} (urls: {})",
        version, hostname, port, urls_print
    );
    eprintln!("state dir: {}", state.store.dir.to_string_lossy());

    // --stdio mode (the client's private server): the standalone contract
    // (`crates/service/src/standalone.rs`) requires the first stdout line to be a JSON
    // document with at least `url`, and the process to end when stdin reaches EOF.
    if std::env::var("ROMACODE_SERVICE_MODE").as_deref() == Ok("stdio") {
        let ready = json::obj_owned(vec![
            (
                "url".to_string(),
                json::s(urls.first().map(String::as_str).unwrap_or_default()),
            ),
            ("pid".to_string(), json::n(std::process::id() as f64)),
            ("version".to_string(), json::s(&version)),
        ]);
        println!("{}", json::to_string(&ready));
        use std::io::{Read as _, Write as _};
        let _ = std::io::stdout().flush();
        std::thread::Builder::new()
            .name("stdin-lease".to_string())
            .spawn(move || {
                let mut buf = [0u8; 4096];
                let mut stdin = std::io::stdin();
                loop {
                    match stdin.read(&mut buf) {
                        Ok(0) | Err(_) => std::process::exit(0),
                        Ok(_) => {}
                    }
                }
            })
            .ok();
    }

    let mut count = 0u64;
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let st = state.clone();
                let version = version.clone();
                let urls = urls.clone();
                std::thread::Builder::new()
                    .name(format!("conn-{}", count))
                    .spawn(move || {
                        handle_conn(stream, st, &version, &urls);
                    })
                    .ok();
                count += 1;
            }
            Err(_) => continue,
        }
    }
    state.status.begin_stopping();
    Ok(())
}

fn handle_conn(stream: std::net::TcpStream, state: Arc<AppState>, version: &str, urls: &[String]) {
    let peer = stream
        .peer_addr()
        .map(|a| a.to_string())
        .unwrap_or_default();
    let mut reader =
        std::io::BufReader::new(stream.try_clone().expect("clone stream for buffered read"));
    let mut writer = stream;
    loop {
        let req = match httpd::read_request(&mut reader) {
            Ok(Some(r)) => r,
            Ok(None) => return,
            Err(_) => return,
        };
        let keep_alive = req
            .header("connection")
            .map(|c| !c.eq_ignore_ascii_case("close"))
            .unwrap_or(true);
        let trace = request_tracing::Trace::new(&req.method, &req.path);
        let resp = dispatch(&req, &state, version, urls, &trace);
        let is_sse = resp.sse;
        if httpd::write_response(&mut writer, &resp, keep_alive && !is_sse).is_err() {
            return;
        }
        if is_sse {
            // stream takeover: the SSE feed, a WebSocket PTY attach, the
            // browser tunnel, the machine-link pairing socket, or the casino
            // table watch — all hold the raw socket after the head
            match resp.stream {
                "ws" => crate::api::ws::run_pty_socket(&mut writer, &state, &req),
                "tunnel" => {
                    crate::handlers_mods::experimental::browser_tunnel::run_tunnel_socket(
                        &mut writer, &state, &req,
                    )
                }
                "mlink" => {
                    crate::handlers_mods::machine::run_machine_link_socket(
                        &mut writer, &state, &req,
                    )
                }
                "table" => crate::api::casino_http::run_table_stream(&mut writer, &state, &req),
                _ => run_sse(&mut writer, &state, &req),
            }
            return;
        }
        if !keep_alive {
            return;
        }
    }
}

/// `event.subscribe` live streaming: server.connected frame, then the
/// subscription's live events, heartbeats every 15 seconds.
fn run_sse(writer: &mut std::net::TcpStream, state: &Arc<AppState>, req: &httpd::Request) {
    let types: Option<Vec<String>> = req.query.get("types").map(|t| {
        t.split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    });
    let (stream_id, sub) = state.feed.subscribe(types);
    let connected = event_feed::Event::plain(
        event_feed::Event::create(),
        "server.connected".into(),
        json::to_string(&json::o(vec![("stream", json::s(&stream_id))])),
    );
    if httpd::write_sse_chunk(writer, &event_feed::frame(&connected)).is_err() {
        return;
    }
    loop {
        match sub.recv_timeout(std::time::Duration::from_secs(
            event_feed::HEARTBEAT_INTERVAL_SECONDS,
        )) {
            Some((Some(frame), false)) => {
                if httpd::write_sse_chunk(writer, &frame).is_err() {
                    return;
                }
            }
            Some((None, false)) => {
                if httpd::write_sse_chunk(writer, event_feed::HEARTBEAT_FRAME).is_err() {
                    return;
                }
            }
            Some((None, true)) => return, // stream halted
            Some((Some(_), true)) => return,
            None => return,
        }
    }
}

/// The full request pipeline: site/CORS -> auth gate -> info gate -> status
/// gate -> router -> handler. Returns the response.
pub fn dispatch(
    req: &httpd::Request,
    state: &Arc<AppState>,
    version: &str,
    urls: &[String],
    trace: &request_tracing::Trace,
) -> httpd::Response {
    let api = api::Api::make_default(state.options.listener.cors.clone());

    // pre-ready gate: /api/info is answered before the app is ready
    let ready = state.status.current() == service_status::State::Ready;
    if !ready && req.path == "/api/info" {
        let password = state.options.listener.password.clone().unwrap_or_default();
        if !password.is_empty() && !process::authorized(req, &password) {
            return basic_auth_response();
        }
        return process::info_response(&state.status, version, urls);
    }

    // 1+2: request-site + CORS (also answers OPTIONS)
    if let Some(r) = api.site_and_cors(req, None) {
        if req.method == "OPTIONS" || r.status == 403 {
            return r;
        }
    }

    // openapi export
    if req.method == "GET" && req.path == routes::OPENAPI_PATH {
        return api::Api::openapi();
    }

    // 3: authorization gate
    let password = state.options.listener.password.clone().unwrap_or_default();
    if !password.is_empty()
        && !process::is_exempt_path(req, true)
        && !process::authorized(req, &password)
    {
        return basic_auth_response();
    }

    if !ready {
        return process::unavailable_response(
            state.status.current() == service_status::State::Failed,
        );
    }

    // router
    let builder = routes::create_routes();
    match routes::find(
        &builder.routes,
        &req.method,
        &req.path,
        builder.max_param_length,
    ) {
        Some((entry, params)) => {
            let resp = route_handler(state, entry.handler, req, &params, trace);
            api.site_and_cors(req, Some(resp))
                .unwrap_or_else(|| httpd::Response::empty(500))
        }
        None => {
            let body = json::o(vec![
                ("_tag", json::s("NotFoundError")),
                (
                    "message",
                    json::s(format!("No route: {} {}", req.method, req.path)),
                ),
            ]);
            httpd::Response::json_v(404, &body)
        }
    }
}

pub fn basic_auth_response() -> httpd::Response {
    httpd::Response::json(
        401,
        json::to_string(&json::o(vec![
            ("_tag", json::s("UnauthorizedError")),
            ("message", json::s("Authentication required")),
        ])),
    )
    .header(
        "www-authenticate",
        "Basic realm=\"romacode\", charset=\"UTF-8\"",
    )
}

/// The engine layer's `Server` (built once per app state at boot).
fn roma_of(state: &Arc<AppState>) -> Arc<srv::Server> {
    state
        .roma
        .lock()
        .unwrap()
        .clone()
        .expect("roma engine server initialized")
}

/// `Result<J, J>` from the engine layer -> an HTTP response; the error
/// document carries its code in `_status`.
fn roma_result(r: Result<json::J, json::J>) -> httpd::Response {
    match r {
        Ok(doc) => httpd::Response::json_v(200, &doc),
        Err(e) => {
            let status = e
                .get("_status")
                .and_then(|v| v.as_f64())
                .unwrap_or(500.0) as u16;
            httpd::Response::json_v(status, &e)
        }
    }
}

/// The request body as a document (an empty object when there is none).
fn roma_body(req: &httpd::Request) -> json::J {
    req.body_json().unwrap_or_else(|| json::o(vec![]))
}

/// The request's query pairs.
fn roma_query(req: &httpd::Request) -> Vec<(String, String)> {
    req.query
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect()
}

/// A `:param` capture as an i64 (0 when missing/unparsable — the engine
/// layer answers "not found" for unknown ids).
fn param_i64(params: &[(String, String)], key: &str) -> i64 {
    params
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, v)| v.parse::<i64>().ok())
        .unwrap_or(0)
}

/// Dispatch a matched route to its module handler (the merged handler
/// registry in code form; handlers.rs documents the same registry as data).
fn route_handler(
    state: &Arc<AppState>,
    op: &str,
    req: &httpd::Request,
    params: &[(String, String)],
    trace: &request_tracing::Trace,
) -> httpd::Response {
    use handlers_mods as h;
    let r = match op {
        // server.server
        "server.info" => h::server::handle(state, op, req, params, trace),
        "server.pair" => h::server::handle(state, op, req, params, trace),
        "server.connect" => h::server::handle(state, op, req, params, trace),
        // server.debug
        "debug.location" | "debug.heapDump" => h::debug::handle(state, op, req, params, trace),
        "debug.location.list" | "debug.location.evict" => h::ops_extra::handle(state, op, req, params, trace),
        // server.migration
        "migration.v1.status" => h::migration::handle(state, op, req, params, trace),
        // server.location
        "location.get" | "location.reload" => h::location::handle(state, op, req, params, trace),
        // server.agent
        "agent.list" | "agent.get" => h::agent::handle(state, op, req, params, trace),
        // server.plugin
        "plugin.list" | "plugin.gui" | "plugin.check" | "plugin.update" => {
            h::plugin::handle(state, op, req, params, trace)
        }
        // server.permission (before the session catch-all: `session.permission.list`
        // also starts with `session.` and would otherwise fall into the session handler's 500)
        "session.permission.list" | "permission.request.list" | "permission.saved.list" => {
            h::permission::handle(state, op, req, params, trace)
        }
        // server.message (before the session catch-all: the message group
        // also mounts under /api/session/:sessionID/message)
        "session.message.list" => h::message::handle(state, op, req, params, trace),
        // ocd API surface (before the session catch-all): saved permission rules,
        // session permission requests, session context usage/raw
        "permission.saved.update" | "permission.saved.remove"
        | "session.permission.create" | "session.permission.get" | "session.permission.reply"
        | "experimental.session.contextUsage" | "experimental.session.contextRaw" => {
            h::ops_extra::handle(state, op, req, params, trace)
        }
        // server.session (+ experimental session ops live in the same module)
        op if op.starts_with("session.") || op.starts_with("experimental.session.") => {
            h::session::handle(state, op, req, params, trace)
        }
        // server.model
        "model.list" | "model.default" => h::model::handle(state, op, req, params, trace),
        // server.generate
        op if op.starts_with("generate.") => h::generate::handle(state, op, req, params, trace),
        // server.voice
        "voice.models" | "voice.session" => h::voice::handle(state, op, req, params, trace),
        // server.provider
        "provider.list" | "provider.get" => h::provider::handle(state, op, req, params, trace),
        // server.integration (handlers/integration.rs: catalog + key credentials)
        // ocd API surface: integration connect attempts (oauth/command) — before
        // the integration catch-all so the connect attempts reach their module
        op if op.starts_with("integration.oauth.") || op.starts_with("integration.command.") => {
            h::ops_extra::handle(state, op, req, params, trace)
        }
        op if op.starts_with("integration.") => {
            h::integration::handle(state, op, req, params, trace)
        }
        // server.websearch
        "websearch.providers" | "websearch.query" => {
            h::websearch::handle(state, op, req, params, trace)
        }
        // server.rtools
        "rtools.catalog" | "rtools.tool" | "rtools.run" | "rtools.ingest" => {
            h::rtools::handle(state, op, req, params, trace)
        }
        // server.flag
        "experimental.flag.get" => h::flag::handle(state, op, req, params, trace),
        // server.mcp (+ the experimental add/remove/connect/disconnect surface the dialogs use)
        "mcp.list" | "mcp.add" | "mcp.remove" | "experimental.mcp.add" | "experimental.mcp.remove"
        | "experimental.mcp.connect" | "experimental.mcp.disconnect" => {
            h::mcp::handle(state, op, req, params, trace)
        }
        // ocd API surface: mcp resources/catalog/client/app
        "mcp.resource.catalog" | "experimental.mcp.app.call" | "experimental.mcp.app.resource"
        | "experimental.mcp.client" | "experimental.mcp.client.token" => {
            h::ops_extra::handle(state, op, req, params, trace)
        }
        // ocd API surface: credentials + secrets + machines (machine.link goes
        // to the machine handler below — it is the pairing handshake, not the
        // machine registry)
        op if op.starts_with("credential.")
            || op.starts_with("experimental.secret.")
            || (op.starts_with("experimental.machine.") && op != "experimental.machine.link") => {
            h::ops_extra::handle(state, op, req, params, trace)
        }
        // ocd API surface: automation run trigger
        "automation.run" | "experimental.automation.run" => h::ops_extra::handle(state, op, req, params, trace),
        // ocd API surface: push sessions/settings
        op if op.starts_with("experimental.push.") => h::ops_extra::handle(state, op, req, params, trace),
        // ocd API surface: artifacts view / persistentPty remove / space write aliases
        "experimental.artifacts.view" => h::artifact::handle(state, op, req, params, trace),
        "experimental.persistentPty.remove" => crate::api::ptyd::handle(state, op, req, params),
        "experimental.space.write" => h::space::handle(state, op, req, params, trace),
        // server.project
        "project.list" | "project.update" => h::project::handle(state, op, req, params, trace),
        // server.form
        "form.list" => h::form::handle(state, op, req, params, trace),
        // server.fs
        op if op.starts_with("fs.") => h::fs::handle(state, op, req, params, trace),
        // server.command
        "command.list" => h::command::handle(state, op, req, params, trace),
        // server.skill
        "skill.list" | "skill.file" | "experimental.skill.file" => h::skill::handle(state, op, req, params, trace),
        // server.rpc
        "rpc.call" => h::rpc::handle(state, op, req, params, trace),
        // server.event
        "event.subscribe" => h::event::handle(state, op, req, params, trace),
        // server.experimental
        "experimental.usage.limits" => h::usage::handle(state, op, req, params, trace),
        "media.get" => h::media::handle(state, op, req, params, trace),
        op if op.starts_with("blob.") => h::blob::handle(state, op, req, params, trace),
        op if op.starts_with("job.") => h::job::handle(state, op, req, params, trace),
        op if op.starts_with("artifacts.") => h::artifact::handle(state, op, req, params, trace),
        op if op.starts_with("automation.") => h::automation::handle(state, op, req, params, trace),
        op if op.starts_with("push.") => h::push::handle(state, op, req, params, trace),
        op if op.starts_with("space.") => h::space::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.blob.") => h::blob::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.artifacts.") => h::artifact::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.automation.") && op != "experimental.automation.run" => h::automation::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.job.") => h::job::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.space.") => h::space::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.persistentPty.") => crate::api::ptyd::handle(state, op, req, params),
        op if op.starts_with("experimental.media.") => h::media::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.push.device.register") || op.starts_with("experimental.push.device.update") || op.starts_with("experimental.push.device.remove") || op.starts_with("experimental.push.get") => h::push::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.push.") => h::ops_extra::handle(state, op, req, params, trace),
        "machine.link" => h::machine::handle(state, op, req, params, trace),
        op if op.starts_with("experimental.machine.link") => h::machine::handle(state, op, req, params, trace),
        // server.pty / persistent-pty (the persistent daemon behind both)
        op if op.starts_with("pty.") => crate::api::ptyd::handle(state, op, req, params),
        op if op.starts_with("persistentPty.") => {
            crate::api::ptyd::handle(state, op, req, params)
        }
        // browser tunnel
        "browser.tunnel" => h::experimental::browser_tunnel::handle(state, op, req, params, trace),
        // server.shell (background shell: runs outlive the request)
        op if op.starts_with("shell.") => crate::api::shellbg::handle(state, op, req, params),
        // casino.* (the api/ folder group: lobby, table, game, bet, hand,
        // wallet, history, odds — with the money-path hardening controls)
        op if op.starts_with("casino.") => crate::api::casino_http::handle(state, op, req, params, trace),
        // proxy / custom-CA diagnostics
        "proxy.status" => crate::api::proxy::status_response(),
        // server.reference
        "reference.list" => h::reference::handle(state, op, req, params, trace),
        // server.worktree
        op if op.starts_with("worktree.") => h::worktree::handle(state, op, req, params, trace),
        // server.vcs
        op if op.starts_with("vcs.") => h::vcs::handle(state, op, req, params, trace),
        // server.config
        op if op.ends_with("config.get")
            || op.ends_with("config.shells")
            || op.ends_with("config.update") =>
        {
            h::config::handle(state, op, req, params, trace)
        }
        // ---- roma engine (srv): the engine API served by the same server ----
        "engine.health" => httpd::Response::json_v(200, &srv::buildinfo::health(&roma_of(state))),
        "engine.ready" => httpd::Response::json_v(200, &srv::scheduler::ready(&roma_of(state))),
        "engine.status" => httpd::Response::json_v(200, &srv::server_mgmt::status(&roma_of(state))),
        "engine.maintenance" => {
            let action = req
                .body_json()
                .and_then(|b| b.get("action").and_then(|v| v.as_str()).map(String::from))
                .unwrap_or_default();
            roma_result(srv::server_mgmt::maintenance(&roma_of(state), &action))
        }
        "tasks.list" => httpd::Response::json_v(200, &srv::tasks::list(&roma_of(state))),
        "tasks.create" => roma_result(srv::tasks::create(&roma_of(state), &roma_body(req))),
        "tasks.get" => roma_result(srv::tasks::get(&roma_of(state), param_i64(params, "id"))),
        "tasks.delete" => roma_result(srv::tasks::delete(&roma_of(state), param_i64(params, "id"))),
        "tasks.goals.list" => {
            roma_result(srv::tasks::list_goals(&roma_of(state), param_i64(params, "id")))
        }
        "tasks.goals.set" => roma_result(srv::tasks::set_goals(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_body(req),
        )),
        "tasks.report.get" => {
            roma_result(srv::tasks::report(&roma_of(state), param_i64(params, "id")))
        }
        "tasks.report.save" => {
            roma_result(srv::tasks::save_report(&roma_of(state), param_i64(params, "id")))
        }
        "tasks.quality" => {
            roma_result(srv::tasks::quality(&roma_of(state), param_i64(params, "id")))
        }
        "tasks.chat" => roma_result(srv::conversations::chat(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_body(req),
        )),
        "tasks.control" => roma_result(srv::task_control::control(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_body(req),
        )),
        "tasks.chat.status" => {
            roma_result(srv::task_control::chat_status(&roma_of(state), param_i64(params, "id")))
        }
        "tasks.intents" => {
            roma_result(srv::task_control::intents(&roma_of(state), param_i64(params, "id")))
        }
        "tasks.activity" => {
            roma_result(srv::task_control::activity(&roma_of(state), param_i64(params, "id")))
        }
        "llm.summary" => httpd::Response::json_v(200, &srv::task_control::llm_summary(&roma_of(state))),
        "llm.records" => roma_result(srv::task_control::llm_records(&roma_of(state))),
        "llm.records.clear" => roma_result(srv::task_control::clear_llm_records(&roma_of(state))),
        "llm.pool" => httpd::Response::json_v(200, &srv::llm::pool(&roma_of(state))),
        "llm.health" => httpd::Response::json_v(200, &srv::llm::health()),
        "llm.refusal" => httpd::Response::json_v(200, &srv::llm::refusal()),
        "llm.refusal.set" => roma_result(srv::llm::set_refusal(&roma_body(req))),
        "conversations.list" => roma_result(srv::conversations::list(&roma_of(state))),
        "conversations.messages" => roma_result(srv::conversations::messages(
            &roma_of(state),
            param_i64(params, "id"),
        )),
        "conversations.delete" => roma_result(srv::conversations::delete(
            &roma_of(state),
            param_i64(params, "id"),
        )),
        "findings.list" => roma_result(srv::findings::list(&roma_of(state), &roma_query(req))),
        "findings.create" => roma_result(srv::findings::create(&roma_of(state), &roma_body(req))),
        "findings.stats" => roma_result(srv::findings::stats(&roma_of(state), &roma_query(req))),
        "findings.get" => roma_result(srv::findings::get(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_query(req),
        )),
        "findings.status" => roma_result(srv::findings::set_status(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_body(req),
            &roma_query(req),
        )),
        "findings.delete" => roma_result(srv::findings::delete(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_query(req),
        )),
        "triggers.list" => httpd::Response::json_v(200, &srv::triggers::list(&roma_of(state))),
        "triggers.add" => roma_result(srv::triggers::add(&roma_of(state), &roma_body(req))),
        "triggers.setEnabled" => {
            let enabled = req
                .body_json()
                .and_then(|b| b.get("enabled").and_then(|v| v.as_bool()))
                .unwrap_or(false);
            roma_result(srv::triggers::set_enabled(param_i64(params, "id") as f64, enabled))
        }
        "notify.list" => httpd::Response::json_v(200, &srv::notify_api::api_list()),
        "chatbridge.list" => httpd::Response::json_v(200, &srv::chatbridge_api::api_list()),
        "sidequestions.parked" => {
            let session = req.query.get("session").cloned().unwrap_or_default();
            httpd::Response::json_v(200, &srv::side_questions::parked(&session))
        }
        "workspace.list" => roma_result(srv::workspace::list(&roma_of(state), &roma_query(req))),
        "workspace.read" => roma_result(srv::workspace::read(&roma_of(state), &roma_query(req))),
        "users.list" => httpd::Response::json_v(200, &srv::users::list(&roma_of(state))),
        "users.create" => roma_result(srv::users::create(&roma_of(state), &roma_body(req))),
        "users.get" => roma_result(srv::users::get(&roma_of(state), param_i64(params, "id"))),
        "users.update" => roma_result(srv::users::update(
            &roma_of(state),
            param_i64(params, "id"),
            &roma_body(req),
        )),
        "users.disable" => {
            let enable = roma_query(req)
                .iter()
                .any(|(k, v)| k == "enable" && (v == "1" || v == "true"));
            roma_result(srv::users::disable(&roma_of(state), param_i64(params, "id"), enable))
        }
        _ => {
            let body = json::o(vec![
                ("_tag", json::s("NotFoundError")),
                ("message", json::s(format!("Unhandled operation: {}", op))),
            ]);
            httpd::Response::json_v(404, &body)
        }
    };
    // defect-response middleware: empty 500s become UnknownError JSON
    if r.status == 500 && r.body.is_empty() {
        return middleware::defect_response::defect_response(req, trace, None);
    }
    r
}

// ---------------------------------------------------------------------------
// The agent folder. The whole agent side of the server — the loop, the session
// state, the system prompt, the permission gate, and the tool/support modules
// the roma agent shares with the Roma engine port (`romacode-roma`,
// the engine layer in `srv/`) — lives in `agent/`.
// These re-exports keep the historical `crate::…` paths used by the handlers
// and the renewal path working.
// ---------------------------------------------------------------------------

pub mod agent;

pub use agent::agent::run_agent_loop;
pub use agent::session::{
    claim_session, message_text_of, publish_inbox_cancelled, publish_inbox_delivered,
    publish_inbox_enqueued, resolve_target,
};

// ---------------------------------------------------------------------------
// The roma engine layer. The Roma engine's HTTP surface and scheduler — the
// 95 engine-server files shared in the reference layout — live here as the
// `srv/` subtree, so the platform serves ONE server. The files
// are unchanged; `extern crate self as romacode_server` above keeps their
// original `romacode_server::…` links compiling, and the engine API is
// mounted on the shared router (routes.rs + route_handler above).
// ---------------------------------------------------------------------------

#[path = "srv/lib.rs"]
pub mod srv;
