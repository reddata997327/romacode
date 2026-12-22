//! ToolCatalog + recorder shims for the live engine: the catalog lives in
//! `tools.rs`; this module re-exports it under the Roma file's name and adds
//! the recorder wrapper (Roma: agent/toolcatalog.go + finding_recorder.go).

pub use super::tools::{ToolSpec, ToolSet};

/// Catalog returns the live engine tool specs (for prompts).
pub fn catalog() -> Vec<ToolSpec> {
    ToolSet::catalog()
}

/// CatalogJSON renders the catalog for a system prompt.
pub fn catalog_json() -> String {
    let specs: Vec<String> = catalog()
        .iter()
        .map(|t| {
            format!(
                "{}: {} — schema {}",
                t.name,
                t.description,
                crate::json::to_string(&t.schema)
            )
        })
        .collect();
    specs.join("\n")
}

/// RecordFinding with dedup (FindingRecorder::record).
pub fn record_finding(
    session: &str,
    vulnclass: &str,
    name: &str,
    severity: &str,
    summary: &str,
    evidence: &str,
    worker: &str,
) -> i64 {
    super::finding_recorder::FindingRecorder::new(session)
        .record(vulnclass, name, severity, summary, evidence, worker)
}
