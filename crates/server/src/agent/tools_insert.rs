//! Batch insert of findings with per-item results (Roma: agent/tools_insert.go).
//! Each item carries its own vulnclass / name / severity / summary / evidence;
//! failures are listed per index so a caller retries only the failed ones.

use super::finding_recorder::FindingRecorder;
use crate::json::J;

/// Batch inserts findings; returns the rendered per-item result.
pub fn batch(recorder: &mut FindingRecorder, items: &[J]) -> String {
    let mut lines = Vec::new();
    for (i, item) in items.iter().enumerate() {
        let vulnclass = item.get("vulnclass").and_then(|v| v.as_str()).unwrap_or("unknown");
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
        let severity = item.get("severity").and_then(|v| v.as_str()).unwrap_or("info");
        let summary = item.get("summary").and_then(|v| v.as_str()).unwrap_or("");
        let evidence = item.get("evidence").and_then(|v| v.as_str()).unwrap_or("");
        if name.trim().is_empty() || summary.trim().is_empty() {
            lines.push(format!("finding {i}: failed (name and summary are required)"));
            continue;
        }
        let id = recorder.record(vulnclass, name, severity, summary, evidence, "worker");
        match id {
            n if n > 0 => lines.push(format!("finding {i}: recorded #{n}")),
            -1 => lines.push(format!("finding {i}: duplicate, skipped")),
            _ => lines.push(format!("finding {i}: failed")),
        }
    }
    lines.join("\n")
}
