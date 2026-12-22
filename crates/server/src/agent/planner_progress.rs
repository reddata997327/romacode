//! Planner progress: did the last planning round change anything? Compares
//! the open-intent set before and after; no change raises
//! PlanningNoProgress so the scheduler stops re-planning in a loop
//! (Roma: agent/planner_progress.go).

use super::goals;

/// The outcome of one planning round.
#[derive(Debug, Clone)]
pub struct PlanningOutcome {
    pub new_intents: usize,
    pub open_before: usize,
    pub open_after: usize,
}

impl PlanningOutcome {
    pub fn made_progress(&self) -> bool {
        self.new_intents > 0 || self.open_after != self.open_before
    }
}

/// Raised when a planning round changed nothing (the scheduler counts these).
#[derive(Debug)]
pub struct PlanningNoProgressError;

impl std::fmt::Display for PlanningNoProgressError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "planning round made no progress (open intents unchanged)")
    }
}

impl std::error::Error for PlanningNoProgressError {}

/// Evaluate one round: `run` is the planning closure; the bookkeeping wraps it.
pub fn evaluate(
    session: &str,
    run: impl FnOnce() -> Result<usize, String>,
) -> Result<PlanningOutcome, PlanningNoProgressError> {
    let open_before = goals::open_intents(session, 10_000).len();
    let new_intents = run().map_err(|_| PlanningNoProgressError)?;
    let open_after = goals::open_intents(session, 10_000).len();
    let outcome = PlanningOutcome {
        new_intents,
        open_before,
        open_after,
    };
    if outcome.made_progress() {
        Ok(outcome)
    } else {
        Err(PlanningNoProgressError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_detection() {
        let out = evaluate("t-progress", || Ok(2)).unwrap();
        assert!(out.made_progress());
        assert!(evaluate("t-progress", || Ok(0)).is_err());
    }
}
