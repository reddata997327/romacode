//! HAR export of captured traffic (Roma: server/traffic_har.rs): the rows
//! the engine recorded render as a minimal HAR 1.2 document.

use romacode_server::agent::runinfo::registry_get;
use romacode_server::json::{self, J};

pub fn export(session: &str) -> J {
    let rows = registry_get(&format!("{session}::traffic"));
    let entries: Vec<J> = rows
        .iter()
        .map(|r| {
            json::o(vec![
                ("startedDateTime", r.get("at").cloned().unwrap_or(J::Null)),
                (
                    "request",
                    json::o(vec![
                        ("method", r.get("method").cloned().unwrap_or(J::Null)),
                        ("url", r.get("url").cloned().unwrap_or(J::Null)),
                    ]),
                ),
                (
                    "response",
                    json::o(vec![
                        ("status", r.get("status").cloned().unwrap_or(J::Null)),
                        ("content", json::o(vec![("text", r.get("body").cloned().unwrap_or(J::Null))])),
                    ]),
                ),
            ])
        })
        .collect();
    json::o(vec![
        ("log", json::o(vec![
            ("version", json::s("1.2")),
            ("creator", json::o(vec![("name", json::s("roma-engine"))])),
            ("entries", J::Arr(entries)),
        ])),
    ])
}
