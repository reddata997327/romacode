//! Finding traffic binding (Roma: server/finding_traffic.rs): attach one
//! captured exchange to a finding (registry rows under
//! `<task>::finding_traffic`).

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn bind(session: &str, finding_id: i64, exchange_id: f64) -> usize {
    registry_push(
        &format!("{session}::finding_traffic"),
        json::o(vec![
            ("finding_id", json::n(finding_id as f64)),
            ("exchange_id", json::n(exchange_id)),
            ("at", json::n(json::now_ms())),
        ]),
    )
}

pub fn for_finding(session: &str, finding_id: i64) -> Vec<J> {
    registry_get(&format!("{session}::finding_traffic"))
        .into_iter()
        .filter(|b| b.get("finding_id").and_then(|v| v.as_f64()) == Some(finding_id as f64))
        .collect()
}
