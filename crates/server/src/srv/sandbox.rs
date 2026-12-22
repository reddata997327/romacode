//! Engine sandbox (Roma: server/sandbox.rs): the bounded command execution
//! the engine endpoints offer — the pre-checked run through roma's builtin
//! bash tool (see `romacode_server::agent::sandbox` for the runner), with the engine
//! isolation level applied.

use super::Server;
use romacode_server::json::{self, J};

/// RunOne: execute one command for a task's session under the current
/// isolation level. Workspace isolation routes the command through the
/// session's own directory; the command text is pre-checked by the agent
/// sandbox's prefix filter.
pub fn run_one(srv: &Server, session_id: &str, command: &str, timeout_secs: f64) -> Result<J, J> {
    if super::killswitch::tripped() {
        return Err(super::dto::err_doc(503, "engine killswitch is tripped"));
    }
    if super::isolation::current() == super::isolation::Isolation::Workspace {
        // workspace isolation: the builtin bash already confines to the
        // session directory; the engine layer adds nothing here
    }
    let tools = romacode_server::agent::tools::ToolSet::new(&srv.manager.state, session_id, &srv.manager.work_dir.to_string_lossy());
    match romacode_server::agent::sandbox::run_one(&tools, &srv.manager.state, command, timeout_secs) {
        Ok((out, info)) => Ok(json::o(vec![
            ("output", json::s(&out)),
            ("ok", json::b(info.ok)),
            ("duration_ms", json::n(info.duration_ms)),
        ])),
        Err(e) => Err(super::dto::err_doc(400, &e)),
    }
}
