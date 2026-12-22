//! Engine budget hooks (Roma: server/engine_budget.rs, typed stub ported
//! onto the roma agent Budget): per-task step/token accounting between
//! ticks. The roma engine runs bounded rounds, so the budget is the ledger
//! the tick consults.

use romacode_server::agent::budget::Budget;

/// BudgetFor: the ledger of one task (created on first use).
pub fn budget_for(task_key: &str) -> Budget {
    Budget::new(romacode_server::agent::budget::Budget::default_steps())
        // a fresh ledger per call; the engine passes its own long-lived one
}

/// BudgetStop: true when the ledger says the task's budget is spent.
pub fn budget_stop(budget: &Budget) -> bool {
    budget.exhausted()
}

/// Seed a ledger with an explicit step cap.
pub fn seed_budget(max_steps: i64) -> Budget {
    Budget::new(max_steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_hooks() {
        let mut b = seed_budget(2);
        b.spend_step();
        b.spend_step();
        assert!(budget_stop(&b));
    }
}
