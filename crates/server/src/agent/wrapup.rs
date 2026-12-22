//! Wrap-up: budget-exhausted runs end with a one-line progress summary
//! (Roma: wrapup.go). The settlement text is a behaviour instruction for the
//! final round — what to report, not any policy.

use super::runinfo::trunc;

/// Summary distills the run's last assistant texts into one operator line.
pub fn summary(messages: &[(String, String)]) -> String {
    let last_text = messages
        .iter()
        .rev()
        .find(|(role, t)| role == "assistant" && !t.trim().is_empty())
        .map(|(_, t)| t.clone())
        .unwrap_or_default();
    if last_text.is_empty() {
        return "Run paused at the step budget; no conclusion yet.".to_string();
    }
    format!("Budget reached. {}", trunc(&last_text.replace('\n', " "), 200))
}

/// SettlementPrompt is the wrap-up instruction injected for the final round.
pub fn settlement_prompt() -> &'static str {
    "You have reached the step budget. Reply with a one-line progress summary for the operator: what was done, what was found, what remains."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_uses_last_assistant_text() {
        let msgs = vec![
            ("user".to_string(), "go".to_string()),
            ("assistant".to_string(), "done thing".to_string()),
        ];
        assert!(summary(&msgs).contains("done thing"));
        assert!(summary(&vec![]).contains("no conclusion"));
    }
}
