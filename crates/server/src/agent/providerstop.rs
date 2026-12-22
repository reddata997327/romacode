//! Stop tracker: normalizes provider finish reasons per session and counts
//! consecutive anomalous stops (empty text, early stop) so the runner can
//! switch strategy (Roma: agent/providerstop.go).

use std::collections::HashMap;

/// One session's finish-reason trail.
pub struct StopTracker {
    trail: HashMap<String, Vec<String>>,
}

impl StopTracker {
    pub fn new() -> Self {
        StopTracker {
            trail: HashMap::new(),
        }
    }

    /// OnStop: feed one finish reason; returns the anomaly streak length.
    /// `stop` / `end_turn` are normal; everything else (length, error,
    /// content-filter, empty) counts as anomalous while it repeats.
    pub fn on_stop(&mut self, session: &str, finish: &str) -> usize {
        let trail = self.trail.entry(session.to_string()).or_default();
        trail.push(finish.to_string());
        let anomalous = |f: &str| !matches!(f, "stop" | "end_turn" | "tool_calls" | "tool-calls");
        let mut streak = 0usize;
        for f in trail.iter().rev() {
            if anomalous(f) {
                streak += 1;
            } else {
                break;
            }
        }
        streak
    }

    /// Reset one session's trail (after the runner changed strategy).
    pub fn reset(&mut self, session: &str) {
        self.trail.remove(session);
    }
}

impl Default for StopTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_anomalous_streaks() {
        let mut t = StopTracker::new();
        assert_eq!(t.on_stop("s", "stop"), 0);
        assert_eq!(t.on_stop("s", "length"), 1);
        assert_eq!(t.on_stop("s", "length"), 2);
        assert_eq!(t.on_stop("s", "stop"), 0);
        t.reset("s");
        assert_eq!(t.on_stop("s", "length"), 1);
    }
}
