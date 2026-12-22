//! Task archive package (Roma: server/task_archive_package.rs): bundle one
//! task's report + findings + facts into a single document (the "package"
//! the archive endpoint serves).

use super::store::Store;
use super::RomaError;
use romacode_server::json::{self, J};

pub fn package(store: &Store, task_id: i64) -> Result<J, RomaError> {
    let task = store
        .get_task(task_id)?
        .ok_or_else(|| RomaError(format!("task {task_id} not found")))?;
    let findings = store.list_findings(task_id)?;
    let nodes = store.list_nodes(task_id, &["goal", "intent", "fact", "hint"], 500)?;
    let findings_doc: Vec<J> = findings
        .iter()
        .map(|f| {
            json::o(vec![
                ("id", json::n(f.id as f64)),
                ("vulnclass", json::s(&f.vulnclass)),
                ("name", json::s(&f.name)),
                ("severity", json::s(&f.severity)),
            ])
        })
        .collect();
    let nodes_doc: Vec<J> = nodes
        .iter()
        .map(|n| {
            json::o(vec![
                ("kind", json::s(&n.kind)),
                ("payload", json::s(&n.payload)),
                ("state", json::s(&n.state)),
            ])
        })
        .collect();
    Ok(json::o(vec![
        ("task", task.doc()),
        ("findings", J::Arr(findings_doc)),
        ("nodes", J::Arr(nodes_doc)),
        ("packaged_at", json::s(&super::util::now_iso())),
    ]))
}
