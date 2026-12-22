//! TaskClock: per-run wall-clock budget (the tasks.timeout handling of the
//! Roma engine, ported for the roma agent runners).

use std::time::{Duration, Instant};

pub struct TaskClock {
    limit: Duration,
    started: Instant,
}

impl TaskClock {
    /// New with the run seconds limit (agents.run_seconds default 1200).
    pub fn new(limit_secs: i64) -> Self {
        TaskClock {
            limit: Duration::from_secs(limit_secs.max(1) as u64),
            started: Instant::now(),
        }
    }

    /// DefaultRunSeconds (agents.run_seconds default).
    pub const DEFAULT_RUN_SECONDS: i64 = 1200;

    pub fn expired(&self) -> bool {
        self.started.elapsed() >= self.limit
    }

    pub fn remaining_secs(&self) -> i64 {
        let left = self.limit.saturating_sub(self.started.elapsed());
        left.as_secs() as i64
    }

    pub fn elapsed_secs(&self) -> i64 {
        self.started.elapsed().as_secs() as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_expiry() {
        let c = TaskClock::new(1);
        assert!(!c.expired());
        assert!(c.remaining_secs() <= 1);
        std::thread::sleep(Duration::from_millis(1010));
        assert!(c.expired());
    }
}
