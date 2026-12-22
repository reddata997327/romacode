//! Runner assembly (Roma: server/assembly.rs): what the server layer
//! hands a run when it starts it — the work root, the deferred info and the
//! task brief in one document.

use super::Server;

/// Assemble the run package for one task.
pub fn assemble(srv: &Server, session_id: &str, task_id: i64) -> romacode_server::json::J {
    let brief = romacode_server::agent::task_brief::doc(&format!("task-{task_id}"));
    let deferred = romacode_server::agent::assembly::DeferredInfo::build(session_id);
    romacode_server::json::o(vec![
        ("task_id", romacode_server::json::n(task_id as f64)),
        ("sessionID", romacode_server::json::s(session_id)),
        ("work_dir", romacode_server::json::s(&srv.manager.work_dir.to_string_lossy())),
        ("brief", brief),
        ("deferred", romacode_server::json::s(&deferred.render())),
    ])
}
