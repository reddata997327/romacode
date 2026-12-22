// Ported from `report/report.go`.
// STATUS: real implementation.
//! Report: per-task markdown report rendering (Go: RenderTaskReport).

use crate::db::db::Store;

/// Render produces the task markdown report: header, goals, facts, intents,
/// findings, activity digest (Go: report.Render).
pub fn render(store: &Store, task_id: i64) -> crate::Result<String> {
    let task = store
        .get_task(task_id)?
        .ok_or_else(|| crate::RomaError(format!("task {task_id} not found")))?;
    let expl = task.exploration_id;
    let goals = store.list_nodes(expl, &["goal"], 50)?;
    let intents = store.list_nodes(expl, &["intent"], 200)?;
    let facts = store.list_nodes(expl, &["fact"], 200)?;
    let findings = store.list_findings(task_id)?;
    let activity = store.list_activity(expl, 40)?;

    let mut md = String::new();
    md.push_str(&format!("# Roma Report - {}\n\n", task.name));
    md.push_str(&format!("- Task ID: {}\n", task.id));
    md.push_str(&format!("- Status: {}\n", task.status));
    md.push_str(&format!("- Goal: {}\n", task.goal));
    md.push_str(&format!("- Created: {}\n\n", task.created_at));

    md.push_str("## Goals\n\n");
    if goals.is_empty() {
        md.push_str("_(no goals registered)_\n");
    } else {
        for g in &goals {
            md.push_str(&format!("- [{}] {}\n", if g.state == "done" { "x" } else { " " }, g.payload));
        }
    }
    md.push_str("\n## Findings\n\n");
    if findings.is_empty() {
        md.push_str("_(no findings)_\n");
    } else {
        md.push_str("| # | Severity | Class | Name | Status |\n|---|---|---|---|---|\n");
        for f in &findings {
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} |\n",
                f.id, crate::triage::normalize(&f.severity), f.vulnclass, f.name, f.status
            ));
        }
        md.push_str("\n### Evidence\n\n");
        for f in &findings {
            md.push_str(&format!("**{}** - {}\n\n> {}\n\n", f.name, f.summary, f.evidence.replace('\n', "\n> ")));
        }
    }
    md.push_str("## Exploration\n\n### Intents\n\n");
    for i in &intents {
        md.push_str(&format!("- (#{} {}) `{}` - {}\n", i.id, i.state, i.priority, i.payload));
    }
    md.push_str("\n### Facts\n\n");
    for f in &facts {
        md.push_str(&format!("- {}\n", crate::db::util::trunc(&f.payload, 300)));
    }
    md.push_str("\n## Activity Digest (last 40)\n\n");
    md.push_str("| # | Worker | Kind | Tool | Summary |\n|---|---|---|---|---|\n");
    for a in activity.iter().rev() {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            a.id,
            a.worker,
            a.kind,
            a.tool,
            crate::db::util::trunc(&a.summary.replace('|', "\\|"), 80)
        ));
    }
    Ok(md)
}

/// Path returns where a task report is stored (Go: report file layout).
pub fn path_for(work_dir: &std::path::Path, task_id: i64) -> std::path::PathBuf {
    work_dir.join("tasks").join(task_id.to_string()).join("report.md")
}

/// SaveTaskReport renders and writes the report, returning the markdown.
pub fn save(store: &Store, work_dir: &std::path::Path, task_id: i64) -> crate::Result<String> {
    let md = render(store, task_id)?;
    let path = path_for(work_dir, task_id);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, &md)?;
    Ok(md)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn render_contains_sections() {
        let s = crate::db::db::Store::open_in_memory().unwrap();
        let t = s.create_task("probe", "d", "check banner").unwrap();
        s.record_finding(t.id, None, "sqli", "SQLi in /login", "high", "union", "payload", "w").unwrap();
        let md = render(&s, t.id).unwrap();
        assert!(md.contains("# Roma Report - probe"));
        assert!(md.contains("## Goals"));
        assert!(md.contains("SQLi in /login"));
        assert!(md.contains("## Exploration"));
    }
}
