//! The system prompt of the roma agent. Base: the builtin `tools::SYSTEM_PROMPT`
//! plus the project's skill catalog, plus the long-term memory brief, the compaction
//! summary and the session's working memory — the same assembly the loop used inline
//! before it moved into this folder. The working-memory block is what keeps the model's
//! continuity across a compaction; the compaction-summary block carries everything the
//! conversation held before the last compaction cut.
//!
//! On top of that, the agent-folder layer (planner / worker / tool-catalog
//! instructions ported for the roma agent) can extend the prompt. It is opt-in
//! per session (`session.agent.mode` in the session document carries the mode
//! name, e.g. `planner` or `worker`); with no mode set the prompt is exactly
//! what it was before, so existing sessions behave unchanged.

use crate::AppState;
use std::sync::Arc;

/// Assembles the system prompt for one agent turn in `directory` (session `session_id`, whose
/// working memory is part of the prompt).
pub fn system_prompt(state: &Arc<AppState>, directory: &str, session_id: &str) -> String {
    let memory_brief = crate::memory::brief(state, directory).unwrap_or_default();
    let compaction = crate::compaction::summary_block(state, session_id);
    let working = crate::memory::working_block(state, session_id);
    let task = crate::pentest::latest_task(state, session_id);
    let skills = format!(
        "{}{}",
        crate::skills::system_prompt(crate::tools::SYSTEM_PROMPT, directory),
        crate::skills::task_prompt(directory, &task),
    );
    let engagement = crate::pentest::prompt_context(state, session_id);
    let base = format!("{skills}{engagement}{memory_brief}{compaction}{working}");
    match agent_mode(state, directory, session_id) {
        Some(mode) => format!("{base}{}", crate::agent::promptcatalog::layer(&mode)),
        None => base,
    }
}

/// The agent mode a session runs in (`session.agent.mode`), if one is set.
/// The document lives in the session list under `agent`; the mode itself only
/// selects which tool-catalog / behaviour layer is appended — never any policy.
fn agent_mode(state: &Arc<AppState>, directory: &str, session_id: &str) -> Option<String> {
    let data = state.store.data.lock().unwrap();
    data.sessions
        .iter()
        .find(|s| s.get("id").and_then(|v| v.as_str()) == Some(session_id))
        .and_then(|s| s.get("agent"))
        .and_then(|a| a.get("mode"))
        .and_then(|m| m.as_str())
        .map(String::from)
        .filter(|m| !m.trim().is_empty())
}
