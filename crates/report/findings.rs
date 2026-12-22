// Ported from `report/findings.go`.
// STATUS: real implementation.
//! Findings section rendering + quality gates for report release.

use crate::db::db::Store;

/// Section renders the findings markdown block alone (Go: findingsSection).
pub fn section(store: &Store, task_id: i64) -> crate::Result<String> {
    let findings = store.list_findings(task_id)?;
    let mut md = String::from("## Findings\n\n");
    if findings.is_empty() {
        md.push_str("_(no findings)_\n");
        return Ok(md);
    }
    for f in &findings {
        md.push_str(&format!(
            "### [{}] {} (#{} )\n\n- Class: {}\n- Status: {}\n- Worker: {}\n\n{}\n\n",
            crate::triage::normalize(&f.severity), f.name, f.id, f.vulnclass, f.status, f.worker, f.summary
        ));
    }
    Ok(md)
}

/// ReleaseCheck gates the report: every high/critical finding must be
/// triaged (confirmed/accepted/rejected/wontfix) before the report ships.
pub struct ReleaseCheck {
    pub ok: bool,
    pub blocking: Vec<String>,
}

pub fn release_check(store: &Store, task_id: i64) -> crate::Result<ReleaseCheck> {
    let findings = store.list_findings(task_id)?;
    let mut blocking = Vec::new();
    for f in &findings {
        if crate::triage::needs_approval(&f.severity) && matches!(f.status.as_str(), "open" | "") {
            blocking.push(format!("#{} [{}] {}", f.id, f.severity, f.name));
        }
    }
    Ok(ReleaseCheck { ok: blocking.is_empty(), blocking })
}
