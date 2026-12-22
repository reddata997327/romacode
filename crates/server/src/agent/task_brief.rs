//! TaskBrief: the short block the runners receive — goal state, the next
//! intents, recent facts, findings count (Roma: agent/task_brief.go;
//! taskBriefRecentCap = 5).

use super::goals;
use super::runinfo::registry_get;
use crate::json::J;

pub const TASK_BRIEF_RECENT_CAP: usize = 5;

/// Render the brief for one session.
pub fn render(session: &str) -> String {
    let state = goals::goal_state(session);
    let mut out = String::new();
    out.push_str(&format!(
        "goal state: {}/{} done\n",
        state.done, state.total
    ));
    let open = goals::open_intents(session, TASK_BRIEF_RECENT_CAP);
    if !open.is_empty() {
        out.push_str("next intents:\n");
        for i in &open {
            if let Some(p) = i.get("payload").and_then(|v| v.as_str()) {
                out.push_str(&format!("- {}\n", super::runinfo::trunc(p, 160)));
            }
        }
    }
    let facts: Vec<String> = registry_get(session)
        .iter()
        .filter(|n| n.get("kind").and_then(|v| v.as_str()) == Some("fact"))
        .filter_map(|n| n.get("payload").and_then(|v| v.as_str()))
        .rev()
        .take(TASK_BRIEF_RECENT_CAP)
        .map(|p| format!("- {}", super::runinfo::trunc(p, 200)))
        .collect();
    if !facts.is_empty() {
        out.push_str("recent facts:\n");
        out.push_str(&facts.join("\n"));
        out.push('\n');
    }
    let findings = super::finding_recorder::FindingRecorder::new(session).count("");
    out.push_str(&format!("findings: {findings}\n"));
    let ledger = super::coverage_ledger::ledger_text(session);
    out.push_str(&ledger);
    out
}

/// The brief as a document (for the feed / tool results).
pub fn doc(session: &str) -> J {
    crate::json::o(vec![("brief", crate::json::s(&render(session)))])
}
