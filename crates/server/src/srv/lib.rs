//! The engine layer of the one server (`romacode-server/src/srv`): the Roma
//! engine's HTTP surface and scheduler ported onto roma's std-only server
//! (`AppState`, the `agent` folder, the `json::J` document model). The roma
//! built-ins (routes, basic auth, the MCP manager, the provider stack, the
//! web UI) stay where they are — this layer adds the engine side: tasks, the
//! goal-driven scheduler, findings, conversations, triggers, the log ring
//! and the workspace readers.
//!
//! The modules here mirror the Roma `server/` tree 1:1; the handler shape
//! changed from axum extractors to plain functions over `&Server` so they
//! plug into roma's own router (`handlers/`, `routes.rs`).

#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(unused_mut)]
#![allow(unused_imports)]
#![allow(clippy::all)]
#![allow(unused_attributes)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(non_upper_case_globals)]
#![allow(unused_parens)]
#![allow(path_statements)]
#![allow(unreachable_patterns)]
#![allow(unused_braces)]
#![allow(unused_labels)]
#![allow(unused_must_use)]

pub mod ask_operator;
pub mod assembly;
pub mod broadcast;
pub mod buildinfo;
pub mod chat_mentions;
pub mod chatbridge;
pub mod chatbridge_api;
pub mod chatbridge_approvals;
pub mod chatbridge_commands;
pub mod chatupload;
pub mod commands;
pub mod constants;
pub mod config;
pub mod constraints_api;
pub mod conversations;
pub mod customtool;
pub mod datadir_private;
pub mod dto;
pub mod engine;
pub mod engine_budget;
pub mod engine_timeout;
pub mod env_scrub;
pub mod envseal;
pub mod execenv_unix;
pub mod execpriv;
pub mod fact_input_schema;
pub mod finding_retests;
pub mod finding_traffic;
pub mod finding_verification;
pub mod finding_workflow;
pub mod findings;
pub mod findings_groups;
pub mod goal_gate;
pub mod goals;
pub mod goals_api;
pub mod intent_intervention;
pub mod intercept;
pub mod intercept_pending_summary;
pub mod isolation;
pub mod killswitch;
pub mod llm;
pub mod llm_context;
pub mod llm_credential_route;
pub mod llmretry;
pub mod login_limit;
pub mod logs;
pub mod logsink;
pub mod manager;
pub mod missing_executable;
pub mod noise;
pub mod notifier;
pub mod notify_api;
pub mod orchestration;
pub mod pathconfine;
pub mod perm;
pub mod platform_tools;
pub mod proxy_pool;
pub mod ready;
pub mod report;
pub mod retarget;
pub mod sandbox;
pub mod scheduler;
pub mod security_headers;
pub mod server_mgmt;
pub mod side_questions;
pub mod skill_gaps;
pub mod skill_usage;
pub mod skill_zip;
pub mod store;
pub mod sync_scopesentry;
pub mod target_fingerprint;
pub mod target_gate_posture;
pub mod task_archive_package;
pub mod task_archives;
pub mod task_assets;
pub mod task_categories;
pub mod task_control;
pub mod task_credentials;
pub mod task_intercept;
pub mod task_llm;
pub mod task_metadata;
pub mod task_outcome;
pub mod task_resolution;
pub mod task_templates;
pub mod tasks;
pub mod tool_usage;
pub mod traffic_har;
pub mod traffic_hooks;
pub mod traffic_ingest;
pub mod traffic_rewrite;
pub mod triggers;
pub mod update_check;
pub mod users;
pub mod util;
pub mod workspace;

use romacode_server::json::{self, J};
use std::sync::{Arc, Mutex};

/// The shared error of the ported engine layer (Roma: `RomaError`).
#[derive(Debug, Clone)]
pub struct RomaError(pub String);

impl std::fmt::Display for RomaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}
impl std::error::Error for RomaError {}

impl From<String> for RomaError {
    fn from(e: String) -> Self {
        RomaError(e)
    }
}
impl From<&str> for RomaError {
    fn from(e: &str) -> Self {
        RomaError(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, RomaError>;

// Ctx lives in the engine core (`romacode_roma::Ctx`, crates/roma). The
// duplicate that used to sit here is removed — one engine context, one
// definition (the duplicate cleanup that came with the one-server merge).

/// The engine's view of one running task (the bridge between the task rows
/// and the roma agent folder: `session` is the roma session the task drives).
#[derive(Debug)]
pub struct Server {
    pub manager: Manager,
    /// The task a manual finding / chat call attaches to when the request
    /// carries none (Roma: srv.task_filter).
    pub task_filter: Mutex<Option<i64>>,
}

impl Server {
    pub fn new(state: Arc<romacode_server::AppState>) -> Self {
        Server {
            manager: Manager::new(state),
            task_filter: Mutex::new(None),
        }
    }
}

/// Manager: what the Roma server module set hangs off (`srv.manager.*`):
/// the app state, the engine handle, the log ring, the work directory.
pub struct Manager {
    pub state: Arc<romacode_server::AppState>,
    pub engine: Mutex<Arc<engine::Engine>>,
    pub logs: Arc<logs::LogCapture>,
    pub work_dir: std::path::PathBuf,
    pub started: f64,
}

impl std::fmt::Debug for Manager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Manager")
            .field("work_dir", &self.work_dir)
            .field("started", &self.started)
            .finish_non_exhaustive()
    }
}

impl Manager {
    pub fn new(state: Arc<romacode_server::AppState>) -> Manager {
        let logs = Arc::new(logs::LogCapture::new(2000));
        let engine = Arc::new(engine::Engine::new(state.clone(), logs.clone()));
        Manager {
            state,
            engine: Mutex::new(engine),
            logs,
            work_dir: std::env::temp_dir().join("roma-engine"),
            started: json::now_ms(),
        }
    }

    pub fn store(&self) -> &'static store::Store {
        store::Store::shared()
    }
}
