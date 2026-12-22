//! Poll-loop detector: flags a worker that repeats the same tool call with
//! the same arguments (Roma: agent/antipoll.go; threshold 3). The detector
//! sees the worker's call trail and returns the note the loop appends to the
//! next tool-result message — an observation about the run, not a policy.

use super::finding_fingerprint::fnv1a_64;
use crate::json::J;

pub const POLL_LOOP_REPEAT_THRESHOLD: usize = 3;

/// A detector bound to one run's call trail (call fingerprints in order).
pub struct PollLoopDetector {
    trail: Vec<u64>,
}

impl PollLoopDetector {
    pub fn new() -> Self {
        PollLoopDetector { trail: Vec::new() }
    }

    /// OnToolCall: feed one call; returns `Some(note)` when the same
    /// (tool, args) combination repeats `POLL_LOOP_REPEAT_THRESHOLD` times.
    pub fn on_tool_call(&mut self, tool: &str, args: &J) -> Option<String> {
        let fp = fnv1a_64(format!("{tool}\u{1f}{:x}", super::finding_fingerprint::fnv1a_64(crate::json::to_string(args).as_bytes())).as_bytes());
        self.trail.push(fp);
        let n = self.trail.len();
        if n >= POLL_LOOP_REPEAT_THRESHOLD
            && self.trail[n - POLL_LOOP_REPEAT_THRESHOLD..].iter().all(|&f| f == fp)
        {
            Some(format!(
                "the same {tool} call repeated {POLL_LOOP_REPEAT_THRESHOLD} times with identical arguments; the run changed nothing between them — vary the input or record what you have so far"
            ))
        } else {
            None
        }
    }
}

impl Default for PollLoopDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_repeats_only() {
        let mut d = PollLoopDetector::new();
        let args = crate::json::o(vec![("path", crate::json::s("a"))]);
        assert!(d.on_tool_call("read", &args).is_none());
        assert!(d.on_tool_call("read", &args).is_none());
        assert!(d.on_tool_call("read", &args).is_some());
        let other = crate::json::o(vec![("path", crate::json::s("b"))]);
        assert!(d.on_tool_call("read", &other).is_none());
    }
}
