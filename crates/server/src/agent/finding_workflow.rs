//! Finding workflow notes: the tool-result annotations that tell a caller
//! what the run's current recording setup supports (Roma:
//! agent/finding_workflow.go). The texts describe the setup — what is on,
//! what is off, what still saves — nothing else.

/// The note when traffic capture is off (setup description).
pub const TRAFFIC_CAPTURE_OFF_NOTE: &str =
    "\nNote: traffic capture is currently OFF for this session, so HTTP traffic is not being recorded. Findings still save with textual/command evidence; enable traffic capture to bind findings to captured traffic.";

/// The note when automatic traffic binding is off.
pub const FINDING_BINDING_OFF_NOTE: &str =
    "\nNote: automatic traffic binding is OFF for this session, so report_finding carries no traffic parameters. Findings save with their evidence and stay unbound.";

/// The note a hint carries when binding is off.
pub const FINDING_BINDING_OFF_HINT_NOTE: &str =
    "\nNote: automatic traffic binding is OFF for this session; keep the verified evidence and any traffic identifiers in the hint text.";

/// Which note applies, given the session's setup flags.
pub fn binding_note(traffic_capture: bool, binding: bool) -> String {
    match (traffic_capture, binding) {
        (true, true) => String::new(),
        (true, false) => FINDING_BINDING_OFF_NOTE.to_string(),
        (false, _) => TRAFFIC_CAPTURE_OFF_NOTE.to_string(),
    }
}

/// True when a finding can be bound to captured traffic in this setup.
pub fn can_bind(traffic_capture: bool, binding: bool) -> bool {
    traffic_capture && binding
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes_follow_the_setup() {
        assert!(binding_note(true, true).is_empty());
        assert!(binding_note(true, false).contains("binding"));
        assert!(binding_note(false, true).contains("capture"));
        assert!(can_bind(true, true));
        assert!(!can_bind(false, false));
    }
}
