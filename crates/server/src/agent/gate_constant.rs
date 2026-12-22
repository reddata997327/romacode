//! Gate-constant detector: when the same (host, path) probe returns the same
//! status + length + body digest N times in a row, the route's response is
//! constant and further identical probes add nothing (Roma:
//! agent/gate_constant.go; thresholds 5 / sweep offset 3). The detector
//! records one fact and stops counting that route.

use super::finding_fingerprint::fnv1a_64;
use super::runinfo::{registry_get, registry_push, registry_set};
use crate::json::{self, J};

pub const GATE_CONSTANT_DEFAULT_N: usize = 5;
pub const SWEEP_LOOP_DEFAULT_OFFSET: usize = 3;
pub const GATE_CONSTANT_MAX_INPUTS_LOG: usize = 20;

fn slot(session: &str) -> String {
    format!("{session}::gate_routes")
}

/// Observe one probe response for a (host, path) route. Returns the recorded
/// fact text once the streak crosses the threshold, then `None` for that
/// route afterwards.
pub fn observe(session: &str, host: &str, path: &str, status: f64, length: f64, body: &str) -> Option<String> {
    let key = format!("{host}{path}");
    let digest = format!("{:016x}", fnv1a_64(body.as_bytes()));
    let mut routes = registry_get(&slot(session));
    let mut fact = None;
    let mut existing = None;
    for (i, r) in routes.iter().enumerate() {
        if r.get("key").and_then(|v| v.as_str()) == Some(key.as_str()) {
            existing = Some(i);
            break;
        }
    }
    let row = match existing {
        Some(i) => routes.remove(i),
        None => json::o(vec![
            ("key", json::s(&key)),
            ("host", json::s(host)),
            ("path", json::s(path)),
            ("status", json::n(0.0)),
            ("length", json::n(0.0)),
            ("digest", json::s("")),
            ("streak", json::n(0.0)),
            ("inputs_tried", J::Arr(vec![])),
            ("recorded", json::b(false)),
        ]),
    };
    let mut row = row;
    let same = row.get("status").and_then(|v| v.as_f64()) == Some(status)
        && row.get("length").and_then(|v| v.as_f64()) == Some(length)
        && row.get("digest").and_then(|v| v.as_str()) == Some(digest.as_str());
    let streak = if same {
        row.get("streak").and_then(|v| v.as_f64()).unwrap_or(0.0) + 1.0
    } else {
        1.0
    };
    row.set("status", json::n(status));
    row.set("length", json::n(length));
    row.set("digest", json::s(&digest));
    row.set("streak", json::n(streak));
    if let Some(J::Arr(inputs)) = row.get_mut("inputs_tried") {
        if inputs.len() < GATE_CONSTANT_MAX_INPUTS_LOG {
            inputs.push(json::n(streak));
        }
    }
    if streak as usize >= GATE_CONSTANT_DEFAULT_N && !row.get("recorded").and_then(|v| v.as_bool()).unwrap_or(false) {
        row.set("recorded", json::b(true));
        fact = Some(format!(
            "gate-constant: {host}{path} returned identical responses (status {status:.0}, {length:.0} bytes, digest {}…) {GATE_CONSTANT_DEFAULT_N} times in a row — further identical probes add nothing",
            &digest[..8.min(digest.len())]
        ));
    }
    registry_set(&slot(session), routes);
    row.set("streak", json::n(streak));
    registry_push(&slot(session), row);
    fact
}

/// The detector's overview for the tool result.
pub fn overview(session: &str) -> String {
    let routes = registry_get(&slot(session));
    if routes.is_empty() {
        return "no probe routes observed yet".into();
    }
    let lines: Vec<String> = routes
        .iter()
        .map(|r| {
            format!(
                "{}{:.0} responses: streak {:.0}, {} bytes",
                r.get("key").and_then(|v| v.as_str()).unwrap_or("?"),
                r.get("status").and_then(|v| v.as_f64()).unwrap_or(0.0),
                r.get("streak").and_then(|v| v.as_f64()).unwrap_or(0.0),
                r.get("length").and_then(|v| v.as_f64()).unwrap_or(0.0),
            )
        })
        .collect();
    lines.join("\n")
}
