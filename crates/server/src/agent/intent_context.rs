//! Intent context: the execution context block a worker receives for one
//! intent — the goal, the intent text, the facts so far, the hints and the
//! tool roster (Roma: agent/intent_context.go). Structure text only.

use super::goals;
use super::runinfo::registry_get;

/// Render the context block for one intent.
pub fn render(session: &str, intent: &str) -> String {
    let state = goals::goal_state(session);
    let facts: Vec<String> = registry_get(session)
        .iter()
        .filter(|n| n.get("kind").and_then(|v| v.as_str()) == Some("fact"))
        .filter_map(|n| n.get("payload").and_then(|v| v.as_str()))
        .rev()
        .take(5)
        .map(|p| format!("- {}", super::runinfo::trunc(p, 200)))
        .collect();
    let hints: Vec<String> = registry_get(session)
        .iter()
        .filter(|n| n.get("kind").and_then(|v| v.as_str()) == Some("hint"))
        .filter_map(|n| n.get("payload").and_then(|v| v.as_str()))
        .map(|p| format!("- {}", super::runinfo::trunc(p, 160)))
        .collect();

    let mut out = String::new();
    out.push_str(&format!(
        "goal state: {}/{} done\nintent: {intent}\n",
        state.done, state.total
    ));
    if !facts.is_empty() {
        out.push_str("recent facts:\n");
        out.push_str(&facts.join("\n"));
        out.push('\n');
    }
    if !hints.is_empty() {
        out.push_str("hints:\n");
        out.push_str(&hints.join("\n"));
        out.push('\n');
    }
    out
}
