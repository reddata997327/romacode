//! Context accounting for the session family. Every model has its own context window; when
//! the next request would reach it, the turn loop compacts (see `compaction`): the compact
//! agent summarizes the generation under the seven summary headings, the summary rides the
//! system prompt, and the turn continues on the same step. This module keeps the numbers that
//! make that work: the per-model window resolution, the projected request size, the per-session
//! meter the step events and the TUI panel render, and where the current context generation
//! starts in the message list.
//!
//! The meter is server-authoritative: the same projected `used / window` number the compaction
//! trigger measures, published with the step events, so the display can never disagree with
//! the trigger. `consumed` accumulates every step's tokens (input, output, reasoning, cache),
//! and `compactions` counts the auto-compactions the session has been through.
//!
//! Per-model windows resolve through one chain (`window_for`): a per-model override in the
//! store config (`contextLimits: {modelID: tokens}`), then the `models` folder catalog
//! (`crates/server/src/models/`, one bucket file per window), then the provider spec's own
//! catalog entry, and the 131,072 default.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::json::{self, J};
use crate::AppState;

/// The largest string value (in bytes) a replayed tool call keeps; longer ones are cut so a
/// big `write`/`edit` payload does not fill the context window again on every later turn.
const MAX_ARGUMENT_STRING_BYTES: usize = 4_000;

fn clip_value(value: J) -> J {
    match value {
        J::Str(s) if s.len() > MAX_ARGUMENT_STRING_BYTES => {
            let mut end = MAX_ARGUMENT_STRING_BYTES;
            while !s.is_char_boundary(end) {
                end -= 1;
            }
            J::Str(format!("{}... [clipped {} bytes]", &s[..end], s.len() - end))
        }
        J::Arr(items) => J::Arr(items.into_iter().map(clip_value).collect()),
        J::Obj(pairs) => J::Obj(pairs.into_iter().map(|(k, v)| (k, clip_value(v))).collect()),
        other => other,
    }
}

/// A tool call's JSON arguments as they are replayed into later requests: every long string value is clipped, the
/// result is still valid JSON. Arguments that do not parse (a stream cut off mid-call) become `{}`, so a provider that
/// validates the replayed call never rejects the history.
pub fn clip_arguments(arguments: &str) -> String {
    if arguments.trim().is_empty() {
        return "{}".to_string();
    }
    match json::parse(arguments) {
        Ok(value) if arguments.len() <= MAX_ARGUMENT_STRING_BYTES => {
            let _ = value;
            arguments.to_string()
        }
        Ok(value) => json::to_string(&clip_value(value)),
        Err(_) => "{}".to_string(),
    }
}

// -------------------------------------------------------------------------------- window resolution

/// The resolved window for one model, given the per-model config override (tokens, when the
/// store config carries `contextLimits[model]`) and the catalog limit. The override
/// wins: it exists for proxies and self-hosted models whose catalog entry is stale.
pub fn resolve_window(override_tokens: Option<f64>, catalog_limit: f64) -> f64 {
    if let Some(tokens) = override_tokens.filter(|tokens| *tokens >= 1_024.0) {
        return tokens;
    }
    if catalog_limit > 0.0 {
        return catalog_limit;
    }
    crate::provider::DEFAULT_CONTEXT_LIMIT
}

/// The context window (prompt + completion, tokens) of the model `session_id` currently talks
/// to. `ROMACODE_CONTEXT_LIMIT` still pins every window (provider.rs), and a per-model
/// `contextLimits` entry in the store config overrides the catalog for one model.
pub fn window_for(state: &AppState, provider_id: &str, model_id: &str) -> f64 {
    let configured = {
        let data = state.store.data.lock().unwrap();
        data.config
            .get("contextLimits")
            .and_then(|limits| limits.get(model_id))
            .and_then(|value| value.as_f64())
    };
    resolve_window(configured, crate::provider::model_context_limit(provider_id, model_id))
}

// ----------------------------------------------------------------------------------- the meter

/// The token estimate of one request part: one token per four bytes, the same approximation
/// the compaction meter (and the provider overhead estimate) uses.
pub fn estimate_tokens(text: &str) -> f64 {
    text.len() as f64 / 4.0
}

/// The projected size of the next request: system prompt, tool schemas (the built-ins and
/// every connected MCP server's), the history tail and this turn's tool follow-ups.
pub fn projected_used(system: &str, schemas: &J, history: &[J], followups: &[J]) -> f64 {
    let mut used = estimate_tokens(system) + estimate_tokens(&json::to_string(schemas));
    for message in history.iter().chain(followups.iter()) {
        used += estimate_tokens(&json::to_string(message));
    }
    used
}

/// The `used / window` meter document the step events carry; the TUI renders it as-is.
/// `consumed` is the session's accumulated step tokens and `compactions` the auto-compaction
/// count - both ride along so the panel shows what the session spent, not only how full the
/// window is.
pub fn meter(used: f64, window: f64, generation: u64, consumed: f64, compactions: u64) -> J {
    json::o(vec![
        ("used", json::n(used)),
        ("window", json::n(window)),
        ("generation", json::n(generation as f64)),
        ("consumed", json::n(consumed)),
        ("compactions", json::n(compactions as f64)),
    ])
}

// -------------------------------------------------------------------------- per-session state

/// The context state of one session: which generation the model is on and where, in the
/// stored message list, the current generation begins. Everything after `start_len` is the
/// live part the model still sees verbatim; everything before it lives in the compaction
/// summary (and in the working memory).
#[derive(Debug, Clone)]
pub struct SessionContext {
    /// 1 is the session's first window; every compaction bumps it.
    pub generation: u64,
    /// The message-list index the current generation starts at (0 until the first compaction).
    pub start_len: usize,
    /// The window the last compaction check or step measured against.
    pub window: f64,
    /// The last projected or reported `used` (what the meter shows between events).
    pub last_used: f64,
    /// Every step's tokens summed (input + output + reasoning + cache) - what the session
    /// consumed so far, shown in the panel.
    pub consumed: f64,
    /// How many auto-compactions the session has been through.
    pub compactions: u64,
}

impl Default for SessionContext {
    fn default() -> Self {
        Self {
            generation: 1,
            start_len: 0,
            window: 0.0,
            last_used: 0.0,
            consumed: 0.0,
            compactions: 0,
        }
    }
}

/// Sessions where a manual compaction (`/compact`) is waiting; consumed at the next step top.
pub type CompactionRequests = Mutex<HashMap<String, bool>>;

fn contexts(state: &AppState) -> std::sync::MutexGuard<'_, HashMap<String, SessionContext>> {
    state.contexts.lock().unwrap()
}

/// Where `build_history` starts: the first message of the current generation. A start beyond
/// the list (a revert shrank it) falls back to the whole list, never to an empty context.
pub fn history_start(state: &AppState, sid: &str, messages_len: usize) -> usize {
    let context = contexts(state).get(sid).cloned().unwrap_or_default();
    let start = context.start_len;
    if start == 0 || start >= messages_len {
        0
    } else {
        start
    }
}

/// The context of a session, inserting the generation-1 default when absent.
pub fn current(state: &AppState, sid: &str) -> SessionContext {
    contexts(state).get(sid).cloned().unwrap_or_default()
}

/// A manual compaction was asked for: consumed by the running loop at its next step (or by
/// the first step of the next turn when the session is idle). The memory agent distills the
/// transcript in the background either way, so the memory is warm before the compaction lands.
pub fn request_compaction(state: &Arc<AppState>, sid: &str) {
    contexts(state).entry(sid.to_string()).or_default();
    state.compaction_requests.lock().unwrap().insert(sid.to_string(), true);
    crate::memory::distill(state, sid, "manual");
}

/// Records one step's consumed tokens (input + output + reasoning + cache) into the session
/// meter: the panel's "consumed" line grows monotonically while `used` sawtooths with the
/// compactions.
pub fn record_step(state: &AppState, sid: &str, consumed: f64) {
    let mut map = contexts(state);
    let entry = map.entry(sid.to_string()).or_default();
    entry.consumed += consumed.max(0.0);
}

/// Updates the session's window and last-used reading without triggering anything: the
/// non-triggering path of the step-top check, so the meter stays live between compactions.
pub fn observe(state: &AppState, sid: &str, used: f64, window: f64) {
    let mut map = contexts(state);
    let entry = map.entry(sid.to_string()).or_default();
    entry.window = window;
    entry.last_used = used;
}

/// Starts a new context generation after a compaction: the generation goes up by one, the
/// current generation starts at `start_len` (the live turn's prompt), and the compaction
/// count rises with it. The caller rebuilds the history from `history_start` afterwards.
pub fn begin_generation(state: &AppState, sid: &str, start_len: usize, used: f64, window: f64) -> SessionContext {
    let generation = {
        let mut map = contexts(state);
        let entry = map.entry(sid.to_string()).or_default();
        entry.generation += 1;
        entry.compactions += 1;
        entry.start_len = start_len;
        entry.window = window;
        entry.last_used = used;
        entry.generation
    };
    eprintln!(
        "[romacode] context: session {sid} generation {generation} begins at {used:.0} / {window:.0} tokens"
    );
    current(state, sid)
}

/// Moves the generation start without counting a compaction: the truncation paths (compaction
/// off, nothing compactable, or a failed compact agent) drop the prefix but wrote no summary,
/// so the panel's `compacted ×N` must not grow.
pub fn advance_start(state: &AppState, sid: &str, start_len: usize, used: f64, window: f64) -> SessionContext {
    let generation = {
        let mut map = contexts(state);
        let entry = map.entry(sid.to_string()).or_default();
        entry.generation += 1;
        entry.start_len = start_len;
        entry.window = window;
        entry.last_used = used;
        entry.generation
    };
    eprintln!(
        "[romacode] context: session {sid} generation {generation} starts at {start_len} (no summary) at {used:.0} / {window:.0} tokens"
    );
    current(state, sid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_token_per_four_bytes() {
        assert_eq!(estimate_tokens(""), 0.0);
        assert_eq!(estimate_tokens("abcd"), 1.0);
        assert_eq!(estimate_tokens("abcdefgh"), 2.0);
    }

    #[test]
    fn the_projection_sums_system_schemas_history_and_followups() {
        let history = vec![json::o(vec![("role", json::s("user")), ("content", json::s(&"a".repeat(400)))])];
        let followups = vec![json::o(vec![("role", json::s("user")), ("content", json::s(&"b".repeat(400)))])];
        let schemas = json::o(vec![("tool", json::s(&"t".repeat(400)))]);
        let used = projected_used(&"s".repeat(400), &schemas, &history, &followups);
        let expected = (400.0
            + json::to_string(&schemas).len() as f64
            + json::to_string(&history[0]).len() as f64
            + json::to_string(&followups[0]).len() as f64)
            / 4.0;
        assert_eq!(used, expected);
        // every part contributes: the four parts are strictly more than their payloads alone
        assert!(used > 400.0);
    }

    #[test]
    fn the_window_resolution_prefers_the_override_then_the_catalog() {
        assert_eq!(resolve_window(Some(1_000_000.0), 131_072.0), 1_000_000.0);
        assert_eq!(resolve_window(None, 200_000.0), 200_000.0);
        assert_eq!(resolve_window(Some(16.0), 200_000.0), 200_000.0, "a nonsense override below the sanity floor is ignored");
        assert_eq!(resolve_window(None, 0.0), crate::provider::DEFAULT_CONTEXT_LIMIT);
    }

    #[test]
    fn long_tool_arguments_are_clipped_but_stay_json() {
        let clipped = clip_arguments(&format!("{{\"a\":\"{}\"}}", "x".repeat(6_000)));
        assert!(clipped.len() < 6_000);
        assert!(json::parse(&clipped).is_ok());
        assert_eq!(clip_arguments(""), "{}");
        assert_eq!(clip_arguments("not json"), "{}");
    }

    #[test]
    fn the_meter_document_carries_used_window_generation_consumed_and_compactions() {
        let doc = meter(87_300.0, 1_048_576.0, 3, 250_000.0, 2);
        assert_eq!(doc.get("used").and_then(|v| v.as_f64()), Some(87_300.0));
        assert_eq!(doc.get("window").and_then(|v| v.as_f64()), Some(1_048_576.0));
        assert_eq!(doc.get("generation").and_then(|v| v.as_f64()), Some(3.0));
        assert_eq!(doc.get("consumed").and_then(|v| v.as_f64()), Some(250_000.0));
        assert_eq!(doc.get("compactions").and_then(|v| v.as_f64()), Some(2.0));
    }

    #[test]
    fn consumed_accumulates_and_a_generation_begins_where_asked() {
        if std::env::var("ROMACODE_SERVER_HOME").is_err() {
            std::env::set_var("ROMACODE_SERVER_HOME", std::env::temp_dir().join("romacode-context-test"));
        }
        let state = AppState::new(crate::options::ServerOptions::default());
        let sid = "ses_context_meter_test";
        record_step(state.as_ref(), sid, 100.0);
        record_step(state.as_ref(), sid, 250.0);
        record_step(state.as_ref(), sid, -5.0, );
        let context = current(state.as_ref(), sid);
        assert_eq!(context.consumed, 350.0, "a negative reading never pulls the total down");
        assert_eq!(context.generation, 1);
        // the first compaction begins generation 2 at the live turn's prompt (index 4)
        let fresh = begin_generation(state.as_ref(), sid, 4, 90_000.0, 131_072.0);
        assert_eq!(fresh.generation, 2);
        assert_eq!(fresh.start_len, 4);
        assert_eq!(fresh.compactions, 1);
        assert_eq!(fresh.consumed, 350.0, "compaction never resets the consumed total");
        // history_start follows the new generation; a start beyond the list falls back
        assert_eq!(history_start(state.as_ref(), sid, 10), 4);
        assert_eq!(history_start(state.as_ref(), sid, 2), 0);
    }
}
