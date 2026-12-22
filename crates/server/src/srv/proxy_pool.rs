//! Proxy pool (Roma: server/proxy_pool.rs): the outbound proxy list the
//! engine fetches through (roma's fetch layer reads ROMA_PROXY env; the
//! pool here is the registry the API serves).

use romacode_server::agent::runinfo::{registry_get, registry_push};
use romacode_server::json::{self, J};

pub fn list() -> Vec<J> {
    let mut rows = registry_get("engine::proxies");
    if rows.is_empty() {
        if let Ok(p) = std::env::var("ROMA_PROXY") {
            rows.push(json::o(vec![("url", json::s(&p)), ("source", json::s("env"))]));
        }
    }
    rows
}

pub fn add(url: &str) -> usize {
    registry_push(
        "engine::proxies",
        json::o(vec![("url", json::s(url)), ("at", json::n(json::now_ms()))]),
    )
}
