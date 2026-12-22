//! Manager: what the engine modules hang off (Roma: server/manager.rs,
//! collapsed onto the roma app state). `Server` in `mod.rs` holds it; this
//! module adds the manager-level helpers: the task filter, the boot sequence
//! and the counters the Roma manager exposed.

use super::Server;
use romacode_server::json::{self, J};

impl Server {
    /// The task manual API calls attach to when the request carries none.
    pub fn set_task_filter(&self, task_id: Option<i64>) {
        *self.task_filter.lock().unwrap() = task_id;
    }

    pub fn task_filter(&self) -> Option<i64> {
        *self.task_filter.lock().unwrap()
    }

    /// Manager boot: the Roma manager loaded config + opened the store; the
    /// roma app state already did that, so boot only records the start line.
    pub fn boot(&self) {
        self.manager.state.publish(
            "engine.boot",
            json::o(vec![("started", json::n(self.manager.started))]),
        );
    }
}

/// The counters the Roma manager served on its status endpoint.
pub fn status(srv: &Server) -> J {
    let store = srv.manager.store();
    json::o(vec![
        ("tasks_total", json::n(store.task_count() as f64)),
        (
            "llm_records",
            json::n(store.list_llm_records(10_000).map(|v| v.len()).unwrap_or(0) as f64),
        ),
        (
            "conversations",
            json::n(store.list_conversations(10_000).map(|v| v.len()).unwrap_or(0) as f64),
        ),
    ])
}
