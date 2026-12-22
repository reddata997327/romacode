//! Spill: when a run's follow-up list grows past the cap, the oldest rounds
//! spill into a file under the run's workspace, so the context stays small
//! while nothing is lost (Roma: agent/spill.go).

use super::filetools;
use crate::json::{self, J};

pub const SPILL_TRIGGER_ROUNDS: usize = 40;

/// The spill file of one session (inside the workspace).
fn spill_path(workspace: &std::path::Path, session: &str) -> std::path::PathBuf {
    filetools::resolve(workspace, &format!("spill/{session}.jsonl")).expect("spill path resolves")
}

/// Spill the oldest rounds when the follow-up list passes the trigger.
/// Returns the number of messages moved out.
pub fn spill_if_needed(
    workspace: &std::path::Path,
    session: &str,
    followups: &mut Vec<J>,
) -> usize {
    if followups.len() <= SPILL_TRIGGER_ROUNDS {
        return 0;
    }
    let overflow = followups.len() - SPILL_TRIGGER_ROUNDS;
    let moved: Vec<J> = followups.drain(..overflow).collect();
    let path = spill_path(workspace, session);
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let text = moved
        .iter()
        .map(|m| json::to_string(m))
        .collect::<Vec<_>>()
        .join("\n");
    // append (the spill file is a log, not a snapshot)
    use std::io::Write as _;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{text}");
    }
    overflow
}

/// How many rounds already spilled for a session.
pub fn spilled(session: &str, workspace: &std::path::Path) -> usize {
    let path = spill_path(workspace, session);
    std::fs::read_to_string(path)
        .map(|t| t.lines().count())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spills_over_the_cap() {
        let dir = std::env::temp_dir().join(format!("roma-spill-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::create_dir_all(&dir);
        let mut followups: Vec<J> = (0..45)
            .map(|i| crate::json::n(i as f64))
            .collect();
        let moved = spill_if_needed(&dir, "s-spill", &mut followups);
        assert_eq!(moved, 45 - SPILL_TRIGGER_ROUNDS);
        assert_eq!(followups.len(), SPILL_TRIGGER_ROUNDS);
        // the spill file holds one line per moved round
        assert_eq!(spilled("s-spill", &dir), moved);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
