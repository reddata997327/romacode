//! Permission view of the engine layer (Roma: server/perm/perm.rs): the
//! engine endpoints read the session permission state through the agent
//! gate; this module renders the engine-side view.

pub fn view(state: &std::sync::Arc<romacode_server::AppState>, session_id: &str, tool: &str) -> romacode_server::json::J {
    let decision = romacode_server::agent::permission::check(state, session_id, tool);
    romacode_server::json::o(vec![
        ("tool", romacode_server::json::s(tool)),
        (
            "decision",
            romacode_server::json::s(match decision {
                romacode_server::agent::permission::Decision::Allow => "allow",
                romacode_server::agent::permission::Decision::Ask => "ask",
                romacode_server::agent::permission::Decision::Deny(_) => "deny",
            }),
        ),
    ])
}
