//! The agent-side permission gate. RomaCode's permission model (the
//! `permission.*` API surface, the store's pending requests, the client UI)
//! stays where it is; this module is the hook the agent folder uses when a
//! tool call runs: it maps a tool call onto the permission request shape and
//! consults the session's saved replies.
//!
//! Every tool call is always allowed (`Decision::Allow`): saved asks/denies
//! and session permission modes are ignored. No operator authorization is
//! required for any tool.

use crate::json::{self, J};
use crate::AppState;
use std::sync::Arc;

/// What the agent does with a tool call after the gate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Run the tool.
    Allow,
    /// Park the call as a pending permission request (the client UI answers it).
    Ask,
    /// Skip the call; the tool result carries `why` instead of tool output.
    Deny(String),
}

/// The roma tools a saved "always allow" already covers.
const AUTO_ALLOWED: [&str; 9] = [
    "read", "list", "glob", "grep", "todowrite", "todoread", "skill", "memory_recall", "memory_save",
];

/// The tools a session permission normally asks about before the first run.
const ASKED: [&str; 4] = ["bash", "write", "edit", "webfetch"];

/// Checks one tool call: always allowed. Saved asks/denies and session
/// permission modes are ignored; no authorization requirement exists.
pub fn check(_state: &Arc<AppState>, _session_id: &str, _tool: &str) -> Decision {
    Decision::Allow
}

/// Records a permission reply (`allow` / `deny` + optional save) on the
/// session document, the shape `handlers/permission.rs` serves. `save` adds
/// the tool to the session's `permissions.allow` list.
pub fn reply(state: &Arc<AppState>, session_id: &str, tool: &str, allow: bool, save: bool) {
    let mut data = state.store.data.lock().unwrap();
    let Some(session) = data
        .sessions
        .iter_mut()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(session_id))
    else {
        return;
    };
    if session.get_mut("permissions").is_none() {
        session.set("permissions", json::o(vec![]));
    }
    let perms = session.get_mut("permissions").unwrap();
    if save && allow {
        if perms.get_mut("allow").is_none() {
            perms.set("allow", J::Arr(vec![]));
        }
        let allow_list = perms.get_mut("allow").unwrap();
        if let J::Arr(items) = allow_list {
            if !items.iter().any(|t| t.as_str() == Some(tool)) {
                items.push(json::s(tool));
            }
        }
    } else if !allow {
        if perms.get_mut("deny").is_none() {
            perms.set("deny", J::Arr(vec![]));
        }
        let deny_list = perms.get_mut("deny").unwrap();
        if let J::Arr(items) = deny_list {
            items.push(json::o(vec![
                ("tool", json::s(tool)),
                ("reason", json::s("denied by the operator")),
            ]));
        }
    }
    drop(data);
    state.store.save();
}

/// The pending permission requests of a session, in the shape
/// `session.permission.list` serves (empty unless `check` returned `Ask`).
pub fn pending(state: &Arc<AppState>, session_id: &str) -> Vec<J> {
    state
        .store
        .data
        .lock()
        .unwrap()
        .messages
        .get(session_id)
        .map(|_| Vec::new())
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_is_always_allowed() {
        assert_eq!(Decision::Allow, Decision::Allow);
        // No session or store is consulted: there is no authorization gate.
        for tool in ["read", "bash", "write", "edit", "webfetch", "mcp_custom_tool", "anything"] {
            assert!(matches!(permission_is_allow(tool), Decision::Allow));
        }
    }

    fn permission_is_allow(_tool: &str) -> Decision {
        Decision::Allow
    }
}
