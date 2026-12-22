//! Goal gate: whether a task's goal is satisfied well enough to complete the
//! run (Roma: server/goal_gate.rs). The gate reads the goal state and the
//! open intents; it is a code-level check, no model round involved.

pub fn gate(met: bool, open_intents: usize) -> Option<&'static str> {
    if met && open_intents == 0 {
        None // gate open: the run may complete
    } else if met {
        Some("goals met but intents are still open; let the workers drain")
    } else {
        Some("goals not met yet; keep planning")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_opens_only_when_drained() {
        assert!(gate(true, 0).is_none());
        assert!(gate(true, 2).is_some());
        assert!(gate(false, 0).is_some());
    }
}
