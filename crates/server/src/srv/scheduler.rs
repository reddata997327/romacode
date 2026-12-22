//! Readiness + broadcast + scheduler/orchestration entries of the engine
//! layer (Roma: server/ready.rs + broadcast.rs + scheduler.rs +
//! orchestration.rs — small real modules over the roma event feed).

use super::Server;
use romacode_server::json::{self, J};

// ---- ready.rs ---------------------------------------------------------------

/// GET /api/ready — the engine layer is ready when the roma app is ready.
pub fn ready(srv: &Server) -> J {
    let state = srv.manager.state.status.current();
    json::o(vec![
        ("ready", json::b(matches!(state, romacode_server::service_status::State::Ready))),
        (
            "state",
            json::s(match state {
                romacode_server::service_status::State::Ready => "ready",
                romacode_server::service_status::State::Failed => "failed",
                _ => "starting",
            }),
        ),
    ])
}

// ---- broadcast.rs -----------------------------------------------------------

/// Engine events go through the roma event feed, so every SSE subscriber
/// sees them; this renders the document (the Roma hub fan-out collapses
/// into `AppState::publish`).
pub fn broadcast_event(srv: &Server, type_: &str, data: J) {
    srv.manager.state.publish(type_, data);
}

// ---- scheduler.rs -----------------------------------------------------------

/// Start the engine if it is not running (manual "run" triggers).
pub fn start_engine(srv: &Server) -> J {
    let running = srv
        .manager
        .engine
        .lock()
        .map(|e| {
            let engine = e.clone();
            engine.start();
            engine.is_running()
        })
        .unwrap_or(false);
    json::o(vec![("engine_running", json::b(running))])
}

pub fn stop_engine(srv: &Server) -> J {
    if let Ok(e) = srv.manager.engine.lock() {
        e.stop();
    }
    json::o(vec![("engine_running", json::b(false))])
}

// ---- orchestration.rs -------------------------------------------------------

/// One synchronous scheduler round for a task ("run now").
pub fn run_task_once(srv: &Server, task_id: i64) -> Result<J, J> {
    let engine = srv
        .manager
        .engine
        .lock()
        .map_err(|_| json::o(vec![("error", json::s("engine lock poisoned"))]))?;
    engine.run_task_once(task_id).map_err(super::dto::internal)
}
