// Ported from `llmpool/health.go` (232 Go LOC).
// STATUS: real implementation.
//! Registry: per-member health state with circuit-open cooldowns. Failures
//! that indicate a profile problem (401 bad key, 402 no credit, 429 rate
//! limit, 5xx, connect errors) trip the circuit; a 4xx from OUR request shape
//! does not (retrying another member cannot fix our bug).

use std::collections::HashMap;
use std::sync::Mutex;

/// Default cooldown when a profile trips (Go: health.go default window).
pub const DEFAULT_COOLDOWN_SECS: u64 = 30;

#[derive(Debug, Default, Clone)]
struct MemberHealth {
    fails: i64,
    trips: i64,
    open_until: Option<std::time::Instant>,
    last_error: String,
}

/// Registry is safe for concurrent use (Go: sync.Mutex-protected map).
#[derive(Default)]
pub struct Registry {
    inner: Mutex<HashMap<i64, MemberHealth>>,
    threshold: i64,
    cooldown: std::time::Duration,
}

impl Registry {
    /// NewRegistry with default threshold (3 consecutive fails) + cooldown.
    pub fn new(threshold: Option<i64>, cooldown: Option<std::time::Duration>) -> Registry {
        Registry {
            inner: Mutex::new(HashMap::new()),
            threshold: threshold.unwrap_or(3),
            cooldown: cooldown.unwrap_or(std::time::Duration::from_secs(DEFAULT_COOLDOWN_SECS)),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<i64, MemberHealth>> {
        self.inner.lock().expect("registry lock")
    }

    /// IsOpen reports whether the member is inside its cooldown window.
    pub fn is_open(&self, member_id: i64) -> bool {
        let map = self.lock();
        match map.get(&member_id) {
            Some(h) => h.open_until.map(|u| std::time::Instant::now() < u).unwrap_or(false),
            None => false,
        }
    }

    /// RecordFailure bumps fails and trips the circuit at the threshold.
    pub fn record_failure(&self, member_id: i64, err: &str) {
        let mut map = self.lock();
        let h = map.entry(member_id).or_default();
        h.fails += 1;
        h.last_error = err.chars().take(300).collect();
        if h.fails >= self.threshold {
            h.trips += 1;
            h.open_until = Some(std::time::Instant::now() + self.cooldown);
            h.fails = 0;
        }
    }

    /// RecordSuccess clears the fail counter and closes the circuit.
    pub fn record_success(&self, member_id: i64) {
        let mut map = self.lock();
        let h = map.entry(member_id).or_default();
        h.fails = 0;
        h.open_until = None;
    }

    /// Snapshot returns the registry state for /api/llm/health.
    pub fn snapshot(&self) -> serde_json::Value {
        let map = self.lock();
        let mut arr = Vec::new();
        for (id, h) in map.iter() {
            arr.push(serde_json::json!({
                "profile_id": id,
                "fails": h.fails,
                "trips": h.trips,
                "open": h.open_until.map(|u| std::time::Instant::now() < u).unwrap_or(false),
                "last_error": h.last_error,
            }));
        }
        serde_json::Value::Array(arr)
    }
}

/// ShouldFailover reports whether the error is a request-establishment
/// failure worth retrying on the next member (Go: health.go classification).
pub fn should_failover(e: &crate::RomaError) -> bool {
    let s = &e.0;
    s.starts_with("establish:") || s.starts_with("read:") || s.starts_with("decode:") || s == "empty completion"
        || s.contains("status 401")
        || s.contains("status 402")
        || s.contains("status 403")
        || s.contains("status 404")
        || s.contains("status 429")
        || s.contains("status 500")
        || s.contains("status 502")
        || s.contains("status 503")
        || s.contains("status 504")
        || s.contains("status 529")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn circuit_trip_and_reset() {
        let r = Registry::new(Some(2), Some(std::time::Duration::from_millis(50)));
        assert!(!r.is_open(1));
        r.record_failure(1, "status 402");
        assert!(!r.is_open(1), "below threshold");
        r.record_failure(1, "status 402");
        assert!(r.is_open(1), "trips at threshold");
        std::thread::sleep(std::time::Duration::from_millis(60));
        assert!(!r.is_open(1), "cooldown expired");
        r.record_success(1);
        assert!(!r.is_open(1));
    }
    #[test]
    fn failover_classification() {
        assert!(should_failover(&crate::RomaError("establish: timeout".into())));
        assert!(should_failover(&crate::RomaError("status 429: slow down".into())));
        assert!(!should_failover(&crate::RomaError("status 400: bad body".into())));
    }
}
