//! Sandbox runner: the engine's bounded command execution. The command runs
//! through roma's builtin `bash` tool (same primitive, same directory), with
//! a pre-check on the command text and the run metadata recorded
//! (Roma: agent/sandbox.go). The pre-check is a plain command filter, not a
//! model-facing rule.

use super::tools::ToolSet;
use crate::json::{self, J};

/// Commands the sandbox runner starts with (setup facts, not advice).
pub const BANNED_PREFIXES: [&str; 3] = ["shutdown", "reboot", "halt"];

/// SandboxRunInfo records one bounded run.
#[derive(Debug, Clone)]
pub struct SandboxRunInfo {
    pub command: String,
    pub ok: bool,
    pub started: f64,
    pub duration_ms: f64,
}

/// RunOne executes one command through the builtin bash tool with a timeout.
pub fn run_one(
    tools: &ToolSet,
    state: &std::sync::Arc<crate::AppState>,
    command: &str,
    timeout_secs: f64,
) -> Result<(String, SandboxRunInfo), String> {
    let first = command.trim().split_whitespace().next().unwrap_or("");
    if BANNED_PREFIXES.contains(&first) {
        return Err(format!("command `{first}` runs outside this runner"));
    }
    let started = crate::json::now_ms();
    let call = crate::tools::Call {
        id: crate::json::id("call"),
        name: "bash".to_string(),
        input: json::o(vec![
            ("command", json::s(command)),
            ("timeout", json::n(timeout_secs.clamp(1.0, 120.0))),
        ]),
    };
    let cx = crate::mcp::ToolCx {
        state,
        session_id: &tools.session_id,
        directory: &tools.directory,
    };
    let result = crate::tools::execute(&call, &cx);
    let info = SandboxRunInfo {
        command: command.to_string(),
        ok: result.is_ok(),
        started,
        duration_ms: crate::json::now_ms() - started,
    };
    result.map(|out| (out, info))
}

/// The run metadata as a document.
pub fn info_doc(info: &SandboxRunInfo) -> J {
    json::o(vec![
        ("command", json::s(&info.command)),
        ("ok", json::b(info.ok)),
        ("duration_ms", json::n(info.duration_ms)),
        ("started", json::n(info.started)),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banned_prefixes_are_known() {
        assert!(BANNED_PREFIXES.contains(&"shutdown"));
        assert!(!BANNED_PREFIXES.contains(&"ls"));
    }
}
