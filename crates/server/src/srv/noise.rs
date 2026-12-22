//! Engine noise level (Roma: server/noise.rs): how chatty the engine feed
//! is right now (activity events per minute, registry-backed).

pub fn level(session: &str) -> usize {
    romacode_server::agent::runinfo::registry_get(&format!("{session}::noise"))
        .iter()
        .map(|r| r.get("repeats").and_then(|v| v.as_f64()).unwrap_or(0.0) as usize)
        .sum()
}
