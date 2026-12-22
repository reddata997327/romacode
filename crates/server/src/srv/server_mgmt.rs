//! Server management (Roma: server/server_mgmt.rs): the engine's own
//! counters and maintenance endpoints over the registry store.

use super::Server;
use romacode_server::json::{self, J};

/// GET /api/engine/status
pub fn status(srv: &Server) -> J {
    let store = srv.manager.store();
    let tasks = store.list_tasks(10_000).unwrap_or_default();
    let by_status = {
        let mut m: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for t in &tasks {
            *m.entry(t.status.clone()).or_insert(0) += 1;
        }
        let mut rows: Vec<J> = m
            .into_iter()
            .map(|(s, n)| json::o(vec![("status", json::s(&s)), ("count", json::n(n as f64))]))
            .collect();
        rows.sort_by_key(|r| r.get("status").and_then(|v| v.as_str()).unwrap_or("").to_string());
        rows
    };
    json::o(vec![
        ("tasks_total", json::n(tasks.len() as f64)),
        ("by_status", J::Arr(by_status)),
        (
            "llm_calls",
            json::n(store.list_llm_records(10_000).map(|v| v.len()).unwrap_or(0) as f64),
        ),
        (
            "logs",
            json::n(srv.manager.logs.len() as f64),
        ),
    ])
}

/// POST /api/engine/maintenance  {action: "clear-llm-records" | "archive-finished"}
pub fn maintenance(srv: &Server, action: &str) -> Result<J, J> {
    match action {
        "clear-llm-records" => {
            let _ = srv.manager.store().exec("DELETE FROM llm_records", &[]);
            Ok(json::o(vec![("cleared", json::b(true))]))
        }
        "archive-finished" => {
            let tasks = srv.manager.store().list_tasks(10_000).unwrap_or_default();
            let mut archived = 0;
            for t in tasks {
                if t.is_finished() {
                    super::task_archives::archive(&t.doc());
                    archived += 1;
                }
            }
            Ok(json::o(vec![("archived", json::n(archived as f64))]))
        }
        _ => Err(super::dto::err_doc(400, "action must be clear-llm-records|archive-finished")),
    }
}
