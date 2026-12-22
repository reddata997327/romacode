//! Engine timeout hooks (Roma: server/engine_timeout.rs, ported onto the
//! roma agent TaskClock): per-task wall-clock deadlines and the settle
//! grace the Roma deadline coordinator used.

use romacode_server::agent::taskclock::TaskClock;

pub const SETTLE_DRAIN_GRACE_SECS: i64 = 90;
pub const DEADLINE_POLL_INTERVAL_SECS: i64 = 2;
pub const DEADLINE_MAX_SLEEP_SECS: i64 = 30;

/// TaskDeadline: the clock of one task (created per run).
pub fn task_deadline(run_seconds: i64) -> TaskClock {
    TaskClock::new(run_seconds)
}

/// ExtendTaskDeadline: a fresh clock with the extended limit.
pub fn extend_task_deadline(current: &TaskClock, extra_secs: i64) -> TaskClock {
    TaskClock::new(current.remaining_secs() + extra_secs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadlines() {
        let c = task_deadline(60);
        assert!(c.remaining_secs() <= 60);
        let e = extend_task_deadline(&c, 30);
        assert!(e.remaining_secs() > c.remaining_secs());
    }
}
