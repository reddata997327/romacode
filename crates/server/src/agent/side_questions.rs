//! Side questions: an operator question that does not need the main loop —
//! answerable from the run's own state, or parked in the deferred queue for
//! the next idle moment (Roma: agent/side_questions.go).

use super::deferred;
use crate::json::{self, J};

/// Handle one side question. If it matches a known state query, the answer
/// comes straight from the registries; otherwise it is parked.
pub fn handle(session: &str, question: &str) -> J {
    let q = question.to_lowercase();
    let direct = if q.contains("finding") && (q.contains("how many") || q.contains("count")) {
        Some(format!(
            "{} findings recorded",
            super::finding_recorder::FindingRecorder::new(session).count("")
        ))
    } else if q.contains("goal") && (q.contains("done") || q.contains("progress")) {
        let state = super::goals::goal_state(session);
        Some(format!(
            "goals: {}/{} done",
            state.done, state.total
        ))
    } else if q.contains("intents") || q.contains("next") {
        let open = super::goals::open_intents(session, 5);
        Some(if open.is_empty() {
            "no open intents".to_string()
        } else {
            let lines: Vec<String> = open
                .iter()
                .filter_map(|i| i.get("payload").and_then(|v| v.as_str()).map(|s| format!("- {s}")))
                .collect();
            format!("open intents:\n{}", lines.join("\n"))
        })
    } else {
        None
    };

    match direct {
        Some(answer) => json::o(vec![
            ("answered", json::b(true)),
            ("answer", json::s(&answer)),
        ]),
        None => {
            deferred::park(session, "question", question);
            json::o(vec![
                ("answered", json::b(false)),
                ("parked", json::b(true)),
            ])
        }
    }
}
