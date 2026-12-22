//! Finding workflow notes for the server layer (Roma:
//! server/finding_workflow.rs): which notes a finding endpoint appends to
//! its result given the session's capture setup.

pub use romacode_server::agent::finding_workflow::{binding_note, can_bind};

/// The note for a manual finding created through the API.
pub fn manual_note(traffic_capture: bool, binding: bool) -> String {
    let base = binding_note(traffic_capture, binding);
    if base.is_empty() {
        "finding recorded; traffic binding is active".to_string()
    } else {
        base.trim_start().to_string()
    }
}
