//! Budget: per-run spend limits (steps + tokens), ported for the roma agent
//! from the Roma engine (agent/budget.go + noa_budget). The turn loop caps
//! rounds with MAX_STEPS; this budget caps the sub-agent runners.

#[derive(Debug, Clone)]
pub struct Budget {
    max_steps: i64,
    steps: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
}

impl Budget {
    pub fn new(max_steps: i64) -> Self {
        Budget {
            max_steps,
            steps: 0,
            input_tokens: 0,
            output_tokens: 0,
        }
    }

    /// Default budget when the caller sets none (40 steps per run).
    pub fn default_steps() -> i64 {
        40
    }

    pub fn spend_step(&mut self) {
        self.steps += 1;
    }

    pub fn spend_tokens(&mut self, input: i64, output: i64) {
        self.input_tokens += input;
        self.output_tokens += output;
    }

    pub fn steps(&self) -> i64 {
        self.steps
    }

    pub fn exhausted(&self) -> bool {
        self.max_steps > 0 && self.steps >= self.max_steps
    }

    pub fn remaining(&self) -> i64 {
        if self.max_steps <= 0 {
            i64::MAX
        } else {
            (self.max_steps - self.steps).max(0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_exhausts() {
        let mut b = Budget::new(3);
        assert!(!b.exhausted());
        for _ in 0..3 {
            b.spend_step();
        }
        assert!(b.exhausted());
        assert_eq!(b.remaining(), 0);
    }
}
