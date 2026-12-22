//! Planner focus: which intents the next planning round concentrates on —
//! open intents ordered by priority, oldest first, with the blocked ones
//! kept at the end (Roma: agent/planner_focus.go).

use super::goals;

/// The focus list: (payload, priority, blocked?) for up to `limit` intents.
pub fn focus(session: &str, limit: usize) -> Vec<(String, i64, bool)> {
    let open = goals::open_intents(session, 200);
    let mut rows: Vec<(String, i64, bool)> = open
        .iter()
        .map(|i| {
            (
                i.get("payload").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                i.get("priority").and_then(|v| v.as_f64()).unwrap_or(5.0) as i64,
                i.get("state").and_then(|v| v.as_str()) == Some("running"),
            )
        })
        .collect();
    // not-blocked first, then by priority number
    rows.sort_by(|a, b| a.2.cmp(&b.2).then(a.1.cmp(&b.1)));
    rows.truncate(limit);
    rows
}

/// The rendered focus block for a planner round.
pub fn render(session: &str, limit: usize) -> String {
    let rows = focus(session, limit);
    if rows.is_empty() {
        return "focus: nothing open".into();
    }
    rows.iter()
        .map(|(p, prio, running)| {
            format!(
                "- [p{prio}{}] {}",
                if *running { " running" } else { "" },
                super::runinfo::trunc(p, 160)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}
