//! LLM retry policy (Roma: server/llmretry.rs): the backoff steps the
//! agent facade applies between provider attempts.

pub const BACKOFF_SECS: [u64; 4] = [1, 2, 5, 10];

pub fn backoff(attempt: usize) -> u64 {
    BACKOFF_SECS[attempt.min(BACKOFF_SECS.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_steps() {
        assert_eq!(backoff(0), 1);
        assert_eq!(backoff(3), 10);
        assert_eq!(backoff(9), 10); // clamped
    }
}
