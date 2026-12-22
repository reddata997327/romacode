//! Login limit (Roma: server/login_limit.rs): the engine endpoint tracks
//! failed basic-auth attempts per source and refuses further tries for a
//! cool-down (code-level; roma's httpd basic-auth stays in process.rs).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

static FAILURES: Mutex<Option<HashMap<String, (usize, Instant)>>> = Mutex::new(None);

const MAX_FAILURES: usize = 10;
const COOLDOWN_SECS: u64 = 300;

pub fn record_failure(source: &str) {
    let mut guard = FAILURES.lock().unwrap();
    let map = guard.get_or_insert_with(HashMap::new);
    let e = map.entry(source.to_string()).or_insert((0, Instant::now()));
    e.0 += 1;
    e.1 = Instant::now();
}

pub fn blocked(source: &str) -> bool {
    let guard = FAILURES.lock().unwrap();
    guard
        .as_ref()
        .and_then(|m| m.get(source))
        .map(|(n, at)| *n >= MAX_FAILURES && at.elapsed().as_secs() < COOLDOWN_SECS)
        .unwrap_or(false)
}
