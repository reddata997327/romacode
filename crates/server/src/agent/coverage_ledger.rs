//! Coverage ledger: the planner wrap-up's gap list — which engine tools have
//! never run in this session (Roma: agent/coverage_ledger.go;
//! plannerLedgerTopGaps = 3, plannerWrapupMaxGaps = 25).

use super::coverage;
use super::tools::ToolSet;

pub const PLANNER_LEDGER_TOP_GAPS: usize = 3;
pub const PLANNER_WRAPUP_MAX_GAPS: usize = 25;

/// The engine tool names that have never been recorded in the session.
pub fn gaps(session: &str) -> Vec<String> {
    let used: Vec<String> = coverage::per_intent(session)
        .into_iter()
        .flat_map(|(_, tools)| tools)
        .collect();
    ToolSet::catalog()
        .iter()
        .map(|t| t.name.to_string())
        .filter(|name| !used.contains(name))
        .collect()
}

/// The ledger text for a planner round: the top gaps only.
pub fn ledger_text(session: &str) -> String {
    let used = coverage::per_intent(session)
        .into_iter()
        .flat_map(|(_, tools)| tools)
        .count();
    let all = gaps(session);
    if all.is_empty() {
        return "coverage ledger: every engine tool has run at least once".into();
    }
    let top: Vec<String> = all
        .iter()
        .take(PLANNER_LEDGER_TOP_GAPS)
        .cloned()
        .collect();
    format!(
        "coverage ledger: {} of {} engine tools unused; top gaps: {}",
        all.len(),
        used + all.len(),
        top.join(", ")
    )
}
