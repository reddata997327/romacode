//! The engine report layer (Roma: report/report.rs + report/quality.rs, the
//! subset the server layer calls): render the task's findings and facts into
//! a Markdown report, score its quality, and persist it under the work dir.

use super::store::Store;
use super::RomaError;
use romacode_server::json::{self, J};

/// Render the Markdown report for one task.
pub fn render(store: &Store, task_id: i64) -> Result<String, RomaError> {
    let task = store
        .get_task(task_id)?
        .ok_or_else(|| RomaError(format!("task {task_id} not found")))?;
    let findings = store.list_findings(task_id)?;
    let nodes = store.list_nodes(task_id, &["fact", "goal"], 200)?;
    let mut md = String::new();
    md.push_str(&format!("# Report: {}\n\n", task.name));
    if !task.description.is_empty() {
        md.push_str(&format!("{}\n\n", task.description));
    }
    md.push_str(&format!("**Goal**: {}\n\n", task.goal));
    md.push_str(&format!("**Status**: {}\n\n", task.status));
    if !findings.is_empty() {
        md.push_str("## Findings\n\n");
        for f in &findings {
            md.push_str(&format!(
                "### [{severity}] {name} ({vulnclass})\n\n{summary}\n\n",
                severity = f.severity,
                name = f.name,
                vulnclass = f.vulnclass,
                summary = f.summary,
            ));
            if !f.evidence.is_empty() {
                md.push_str(&format!("```\n{}\n```\n\n", super::util::trunc(&f.evidence, 2000)));
            }
        }
    } else {
        md.push_str("## Findings\n\nNo findings recorded.\n\n");
    }
    let facts: Vec<&super::store::NodeRow> = nodes.iter().filter(|n| n.kind == "fact").collect();
    if !facts.is_empty() {
        md.push_str("## Conclusions\n\n");
        for n in facts {
            md.push_str(&format!("- {}\n", super::util::trunc(&n.payload, 400)));
        }
        md.push('\n');
    }
    Ok(md)
}

/// Render + persist the report under the work dir; returns the Markdown.
pub fn save(store: &Store, task_id: i64) -> Result<String, RomaError> {
    let md = render(store, task_id)?;
    let dir = std::env::temp_dir().join("roma-engine").join("reports");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join(format!("task-{task_id}.md"));
    std::fs::write(&path, &md).map_err(|e| RomaError(format!("write report: {e}")))?;
    Ok(md)
}

/// Quality score: coverage of goals, findings recorded, facts recorded.
pub fn score(store: &Store, task_id: i64) -> Result<J, RomaError> {
    let goals = store.list_nodes(task_id, &["goal"], 1000)?;
    let done = goals.iter().filter(|g| g.state == "done").count();
    let facts = store.list_nodes(task_id, &["fact"], 1000)?.len();
    let findings = store.list_findings(task_id)?.len();
    let total = goals.len().max(1);
    Ok(json::o(vec![
        ("goals_done", json::n(done as f64)),
        ("goals_total", json::n(goals.len() as f64)),
        ("facts", json::n(facts as f64)),
        ("findings", json::n(findings as f64)),
        (
            "score",
            json::n(((done as f64 / total as f64) * 0.7 + (facts.min(20) as f64 / 20.0) * 0.3) * 100.0),
        ),
    ]))
}
