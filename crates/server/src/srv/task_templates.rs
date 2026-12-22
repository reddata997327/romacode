//! Task templates (Roma: server/task_templates.rs): named goal templates
//! the create-task endpoint can reference.

use romacode_server::json::{self, J};

fn templates() -> Vec<J> {
    vec![
        json::o(vec![
            ("name", json::s("workspace-recon")),
            ("goal", json::s("Enumerate the workspace and record every artifact")),
            ("category", json::s("recon")),
        ]),
        json::o(vec![
            ("name", json::s("single-finding")),
            ("goal", json::s("Verify one reported issue end to end and record it")),
            ("category", json::s("report")),
        ]),
    ]
}

pub fn list() -> J {
    json::o(vec![("items", J::Arr(templates()))])
}

pub fn find(name: &str) -> Option<J> {
    templates()
        .into_iter()
        .find(|t| t.get("name").and_then(|v| v.as_str()) == Some(name))
}
