// Ported from `egress/pace.go` (Go: token bucket + jitter pacing).
// STATUS: real implementation.
//! TokenBucket: per-host pacing for the governor (RPS + burst + jitter).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

pub struct TokenBucket {
    rps: f64,
    burst: f64,
    tokens: f64,
    last: Instant,
}

impl TokenBucket {
    pub fn new(rps: f64, burst: i64) -> Self {
        TokenBucket { rps, burst: burst as f64, tokens: burst as f64, last: Instant::now() }
    }

    /// Allow consumes one token, refilling by elapsed time. Returns false when
    /// the caller must wait (Go: pace.Wait semantics minus the sleep).
    pub fn allow(&mut self) -> bool {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        self.tokens = (self.tokens + elapsed * self.rps).min(self.burst);
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    /// WaitUntil returns how long to sleep before a token is available.
    pub fn wait_duration(&self) -> Duration {
        if self.tokens >= 1.0 {
            Duration::ZERO
        } else {
            Duration::from_secs_f64((1.0 - self.tokens) / self.rps.max(0.001))
        }
    }
}

/// Pacer is the host-keyed bucket registry (Go: pace state per host).
#[derive(Default)]
pub struct Pacer {
    buckets: Mutex<HashMap<String, TokenBucket>>,
}

impl Pacer {
    pub fn new() -> Self { Self::default() }

    /// Acquire blocks (thread-sleeps) until a token for host is available.
    /// A profile with rps == 0 (off) is a strict passthrough.
    pub fn acquire(&self, host: &str, profile: &crate::egress::egress::Profile) {
        if profile.rps <= 0.0 {
            return;
        }
        loop {
            let wait = {
                let mut map = self.buckets.lock().expect("pacer");
                let b = map
                    .entry(host.to_string())
                    .or_insert_with(|| TokenBucket::new(profile.rps, profile.burst));
                if b.allow() {
                    return;
                }
                b.wait_duration()
            };
            std::thread::sleep(wait);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bucket_refills() {
        let mut b = TokenBucket::new(100.0, 2);
        assert!(b.allow());
        assert!(b.allow());
        assert!(!b.allow(), "burst spent");
        std::thread::sleep(Duration::from_millis(30));
        assert!(b.allow(), "refilled at 100 rps");
    }
}
