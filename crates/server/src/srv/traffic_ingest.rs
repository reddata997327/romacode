//! Traffic ingest (Roma: server/traffic_ingest.rs): record one captured
//! exchange into the session's traffic registry (the rows traffic_har
//! exports).

use romacode_server::agent::runinfo::registry_push;
use romacode_server::json::{self, J};

pub fn record(session: &str, method: &str, url: &str, status: f64, body: &str) -> usize {
    registry_push(
        &format!("{session}::traffic"),
        json::o(vec![
            ("method", json::s(method)),
            ("url", json::s(url)),
            ("status", json::n(status)),
            ("body", json::s(&romacode_server::agent::runinfo::trunc(body, 4000))),
            ("at", json::s(&super::util::now_iso())),
        ]),
    )
}
