//! Skill gaps (Roma: server/skill_gaps.rs): which engine tools never ran
//! (the coverage ledger) rendered as the API's gap list.

pub fn gaps(session: &str) -> Vec<String> {
    romacode_server::agent::coverage_ledger::gaps(&format!("{session}"))
}
