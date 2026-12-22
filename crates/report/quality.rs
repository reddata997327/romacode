// Ported from `report/quality.go`.
// STATUS: real implementation.
//! Report quality score: coverage of goals, findings triage, activity volume.

use crate::db::db::Store;
use serde_json::json;

/// Score computes a 0-100 quality score with component breakdown
/// (Go: report quality score).
pub fn score(store: &Store, task_id: i64) -> crate::Result<serde_json::Value> {
    let task = store
        .get_task(task_id)?
        .ok_or_else(|| crate::RomaError(format!("task {task_id} not found")))?;
    let expl = task.exploration_id;
    let goals = store.list_nodes(expl, &["goal"], 100)?;
    let facts = store.list_nodes(expl, &["fact"], 500)?;
    let findings = store.list_findings(task_id)?;
    let activity = store.list_activity(expl, 1000)?;

    // goals coverage: 40 pts
    let goals_done = goals.iter().filter(|g| g.state == "done").count();
    let goals_pts = if goals.is_empty() { 0.0 } else { 40.0 * goals_done as f64 / goals.len() as f64 };

    // findings triage: 30 pts (triaged = not open)
    let triaged = findings.iter().filter(|f| !matches!(f.status.as_str(), "open" | "")).count();
    let triage_pts = if findings.is_empty() { 30.0 } else { 30.0 * triaged as f64 / findings.len() as f64 };

    // evidence volume: 20 pts (facts + tool results)
    let tool_steps = activity.iter().filter(|a| a.kind == "tool_result").count();
    let evidence_pts = ((facts.len() as f64 / 10.0).min(1.0) * 10.0)
        + ((tool_steps as f64 / 10.0).min(1.0) * 10.0);

    // activity breadth: 10 pts (>=5 distinct tools)
    let mut tools = std::collections::HashSet::new();
    for a in &activity {
        if !a.tool.is_empty() { tools.insert(a.tool.clone()); }
    }
    let breadth_pts = (tools.len() as f64 / 5.0).min(1.0) * 10.0;

    let total = goals_pts + triage_pts + evidence_pts + breadth_pts;
    Ok(json!({
        "score": total.round() as i64,
        "components": {
            "goals": goals_pts.round() as i64,
            "triage": triage_pts.round() as i64,
            "evidence": evidence_pts.round() as i64,
            "breadth": breadth_pts.round() as i64,
        },
        "goals_done": goals_done,
        "goals_total": goals.len(),
        "facts": facts.len(),
        "findings": findings.len(),
        "tool_steps": tool_steps,
        "distinct_tools": tools.len(),
    }))
}
