//! The agent session state: what the loop and the handlers share around one
//! session. Claiming a session (one loop at a time), the prompt inbox
//! (enqueued / delivered / cancelled), the steer drain, and the provider
//! target a session currently talks to. Moved out of `lib.rs` so the `agent`
//! folder owns the whole agent side and the server root only routes.

use crate::json::{self, J};
use crate::provider;
use crate::fetch;
use crate::AppState;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

/// Marks the session busy and returns its interrupt flag, or `None` when something already runs in it.
pub fn claim_session(state: &Arc<AppState>, sid: &str) -> Option<Arc<AtomicBool>> {
    let mut running = state.running.lock().unwrap();
    if running.contains_key(sid) {
        return None;
    }
    let flag = Arc::new(AtomicBool::new(false));
    running.insert(sid.to_string(), flag.clone());
    Some(flag)
}

/// Starts what arrived while the session was busy: unread prompts. (The old queued-compaction
/// slot is gone — a `/renew` is a flag the running loop consumes at its next step.)
pub fn run_queued(state: &Arc<AppState>, sid: &str) {
    let waiting = state.store.data.lock().unwrap().inbox.get(sid).is_some_and(|i| !i.is_empty());
    if waiting {
        super::agent::run_agent_loop(state, sid);
    }
}

/// The inbox item of a user prompt: `{type: "user", payload, delivery}`. The payload is read from the
/// prompt message already appended to the session (text / files / agents).
fn inbox_user_item(state: &Arc<AppState>, sid: &str, msg_id: &str, delivery: &str) -> J {
    let (text, files, agents) = {
        let data = state.store.data.lock().unwrap();
        let mut text = String::new();
        let mut files = J::Arr(vec![]);
        let mut agents = J::Arr(vec![]);
        if let Some(items) = data.inbox.get(sid) {
            for item in items {
                if item.get("id").and_then(|v| v.as_str()) == Some(msg_id) {
                    text = item
                        .get("text")
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    if let Some(f) = item.get("files") {
                        files = f.clone();
                    }
                    if let Some(a) = item.get("agents") {
                        agents = a.clone();
                    }
                    break;
                }
            }
        }
        if text.is_empty() {
            // Fall back to the messages store (the prompt is already appended there).
            if let Some(msgs) = data.messages.get(sid) {
                for m in msgs.iter().rev() {
                    if m.get("id").and_then(|v| v.as_str()) == Some(msg_id) {
                        text = m
                            .get("text")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string();
                        if let Some(f) = m.get("files") {
                            files = f.clone();
                        }
                        if let Some(a) = m.get("agents") {
                            agents = a.clone();
                        }
                        break;
                    }
                }
            }
        }
        (text, files, agents)
    };
    json::o(vec![
        ("type", json::s("user")),
        (
            "payload",
            json::o(vec![
                ("text", json::s(&text)),
                ("files", files),
                ("agents", agents),
            ]),
        ),
        ("delivery", json::s(delivery)),
    ])
}

/// Publish `session.inbox.enqueued` for a user prompt, and remember it in the inbox store.
pub fn publish_inbox_enqueued(state: &Arc<AppState>, sid: &str, msg_id: &str, delivery: &str) {
    let item = inbox_user_item(state, sid, msg_id, delivery);
    let mut data = state.store.data.lock().unwrap();
    let entry = data.inbox.entry(sid.to_string()).or_default();
    entry.retain(|i| i.get("id").and_then(|v| v.as_str()) != Some(msg_id));
    let mut item = item.clone();
    item.set("id", json::s(msg_id));
    item.set("sessionID", json::s(sid));
    item.set("time", json::o(vec![("created", json::n(json::now_ms()))]));
    entry.push(item.clone());
    drop(data);
    state.store.save();
    let item_doc = json::o(vec![
        ("sessionID", json::s(sid)),
        ("inboxID", json::s(msg_id)),
        ("item", item),
    ]);
    state.publish("session.inbox.enqueued", item_doc);
}

/// The text of every `steer` prompt admitted to the session since the last drain, oldest first. A `queue`
/// prompt (or a steer already delivered into `delivered`) is left for the next turn.
pub(crate) fn drain_inbox_steers(
    state: &Arc<AppState>,
    sid: &str,
    delivered: &mut std::collections::HashSet<String>,
) -> Vec<String> {
    let items = state
        .store
        .data
        .lock()
        .unwrap()
        .inbox
        .get(sid)
        .cloned()
        .unwrap_or_default();
    let mut out = Vec::new();
    for item in items.iter() {
        if item.get("delivery").and_then(|v| v.as_str()) != Some("steer") {
            continue;
        }
        let id = match item.get("id").and_then(|v| v.as_str()).map(String::from) {
            Some(id) => id,
            None => continue,
        };
        if delivered.contains(&id) {
            continue;
        }
        delivered.insert(id.clone());
        out.push(
            item.get("text")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string(),
        );
    }
    out
}

/// Publish `session.inbox.delivered` for every prompt in `ids` that is still in the inbox, then remove the
/// steered ones so the next turn does not deliver them again.
pub(crate) fn publish_inbox_delivered_many(state: &Arc<AppState>, sid: &str, ids: &[String]) {
    if ids.is_empty() {
        return;
    }
    let present: Vec<String> = {
        let data = state.store.data.lock().unwrap();
        let items = data.inbox.get(sid).cloned().unwrap_or_default();
        ids.iter()
            .filter(|id| {
                items
                    .iter()
                    .any(|i| i.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
            })
            .cloned()
            .collect()
    };
    for id in &present {
        publish_inbox_delivered(state, sid, id);
    }
}

/// Publish `session.inbox.delivered` — the runner has consumed this prompt, so it leaves the pending list.
pub fn publish_inbox_delivered(state: &Arc<AppState>, sid: &str, msg_id: &str) {
    let data = state.store.data.lock().unwrap();
    let present = data.inbox.get(sid).is_some_and(|items| {
        items
            .iter()
            .any(|i| i.get("id").and_then(|v| v.as_str()) == Some(msg_id))
    });
    drop(data);
    if present {
        state.publish(
            "session.inbox.delivered",
            json::o(vec![
                ("sessionID", json::s(sid)),
                ("inboxID", json::s(msg_id)),
            ]),
        );
        if let Some(items) = state.store.data.lock().unwrap().inbox.get_mut(sid) {
            items.retain(|i| i.get("id").and_then(|v| v.as_str()) != Some(msg_id));
        }
        state.store.save();
    }
}

/// Publish `session.inbox.cancelled` — a queued prompt was discarded, so it leaves the pending list.
pub fn publish_inbox_cancelled(state: &Arc<AppState>, sid: &str, msg_id: &str) {
    state.publish(
        "session.inbox.cancelled",
        json::o(vec![
            ("sessionID", json::s(sid)),
            ("inboxID", json::s(msg_id)),
        ]),
    );
}

/// The provider and model a session talks to right now.
pub struct Target {
    pub hosted: Option<(&'static provider::Spec, String)>,
    pub local: Option<fetch::FetchTarget>,
    pub missing_key: Option<&'static provider::Spec>,
    pub provider_id: String,
    pub model_id: String,
}

pub fn resolve_target(state: &Arc<AppState>, session_id: &str) -> Target {
    let model_ref = {
        let data = state.store.data.lock().unwrap();
        data.session_models
            .get(session_id)
            .cloned()
            .unwrap_or_else(|| json::o(vec![]))
    };
    // No selection (or an old `synthetic/default` one) means "not chosen": the resolution below picks the first
    // connected provider instead. There is no placeholder model.
    let mut provider_id = model_ref
        .get("providerID")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut model_id = model_ref
        .get("modelID")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if provider_id == "synthetic" {
        provider_id.clear();
        model_id.clear();
    }

    // resolve the target: the chosen hosted provider with a key, else (when nothing is chosen) the first
    // connected hosted provider, else a local OpenAI-compatible backend that answers /models
    let mut hosted: Option<(&'static provider::Spec, String)> = None;
    let mut missing_key: Option<&'static provider::Spec> = None;
    if let Some(spec) = provider::find(&provider_id) {
        provider_id = spec.id.to_string();
        hosted = provider::key_for(spec).map(|key| (spec, key));
        if hosted.is_none() && provider_id != "synthetic" {
            missing_key = Some(spec);
        }
    }
    if hosted.is_none() {
        // the configured default model (config.model) wins before "first of the first provider"
        let configured: Option<(String, String)> = {
            let data = state.store.data.lock().unwrap();
            data.config.get("model").and_then(|m| {
                let provider = m.get("providerID").and_then(|v| v.as_str()).unwrap_or("");
                let id = m
                    .get("modelID")
                    .and_then(|v| v.as_str())
                    .or_else(|| m.get("model").and_then(|v| v.as_str()))
                    .unwrap_or("");
                (provider.to_string(), id.to_string()).into()
            })
        };
        if let Some((pid, mid)) =
            configured.filter(|(pid, mid)| !pid.is_empty() && !mid.is_empty())
        {
            if let Some(spec) = provider::find(&pid) {
                if let Some(key) = provider::key_for(spec) {
                    hosted = Some((spec, key));
                    provider_id = pid;
                    model_id = mid;
                }
            }
        }
        if hosted.is_none() {
            // With no explicit or configured model, route the first call to a model suited to
            // the task (fast extraction vs coding vs security reasoning). Once the session
            // has an explicit selection, later turns can route again when the task changes.
            let task = {
                let data = state.store.data.lock().unwrap();
                data.messages.get(session_id)
                    .and_then(|items| items.iter().rev().find(|m| m.get("type").and_then(|v| v.as_str()) != Some("assistant")))
                    .map(message_text)
                    .unwrap_or_default()
            };
            if let Some((pid, mid)) = provider::task_model_choice(&task) {
                if let Some(spec) = provider::find(&pid) {
                    if let Some(key) = provider::key_for(spec) {
                        hosted = Some((spec, key));
                        provider_id = pid;
                        model_id = mid;
                    }
                }
            }
        }
        if hosted.is_none() {
            if let Some((pid, mid)) = provider::default_choice() {
                if let Some(spec) = provider::find(&pid) {
                    if let Some(key) = provider::key_for(spec) {
                        hosted = Some((spec, key));
                        provider_id = pid;
                        model_id = mid;
                    }
                }
            }
        }
    }
    let mut local: Option<fetch::FetchTarget> = None;
    if hosted.is_none() {
        for target in fetch::probe_local_targets() {
            if fetch::is_reachable(&target) {
                provider_id = format!("local-{}", target.port);
                if model_id == "default" || model_id.is_empty() {
                    model_id = fetch::first_model(&target).unwrap_or_else(|| "default".to_string());
                }
                local = Some(target);
                break;
            }
        }
    }

    Target {
        hosted,
        local,
        missing_key,
        provider_id,
        model_id,
    }
}

/// The conversation sent with every request: the tail of the current context generation (last 20
/// messages). `since` is where the generation starts — 0 for a session that never renewed, the
/// live turn's prompt index after one. `skip` are this turn's own assistant messages (their steps
/// are replayed from the turn's follow-ups). The long-term memory rides in the system prompt, not
/// in the history, so a renewal never changes what the transcript shows — only what this sends.
pub fn build_history(
    messages: &[J],
    skip: &std::collections::HashSet<String>,
    since: usize,
) -> Vec<J> {
    let mut history: Vec<J> = Vec::new();
    let entry = |m: &J| -> Option<J> {
        let role = m.get("type").and_then(|v| v.as_str()).unwrap_or("user");
        let role = if role == "assistant" { "assistant" } else { "user" };
        let text = message_text(m);
        if text.trim().is_empty() {
            return None;
        }
        Some(json::o(vec![("role", json::s(role)), ("content", json::s(&text))]))
    };
    let id_of = |m: &J| m.get("id").and_then(|v| v.as_str()).map(String::from);
    // a stale start beyond the list (a revert shrank it) falls back to the whole list
    let since = if since == 0 || since >= messages.len() { 0 } else { since };
    let tail: Vec<&J> = messages[since..]
        .iter()
        .filter(|m| !id_of(m).is_some_and(|id| skip.contains(&id)))
        .collect();
    let start = tail.len().saturating_sub(20);
    let tail = &tail[start..];
    history.extend(tail.iter().filter_map(|m| entry(m)));
    history
}

/// The text of a message document: every `text` part joined with newlines.
pub fn message_text_of(m: &J) -> String {
    message_text(m)
}

fn message_text(m: &J) -> String {
    m.get("parts")
        .and_then(|p| p.as_arr())
        .map(|parts| {
            parts
                .iter()
                .filter_map(|p| {
                    p.get("text")
                        .and_then(|t| t.as_str())
                        .map(|s| s.to_string())
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod renewal_tests {
    use super::*;
    use std::collections::HashSet;

    fn msg(id: &str, kind: &str, text: &str) -> J {
        json::o(vec![
            ("id", json::s(id)),
            ("type", json::s(kind)),
            ("parts", J::Arr(vec![json::o(vec![("type", json::s("text")), ("text", json::s(text))])])),
        ])
    }

    fn legacy_summary(id: &str, text: &str) -> J {
        json::o(vec![
            ("id", json::s(id)),
            ("type", json::s("compaction")),
            ("status", json::s("completed")),
            ("reason", json::s("auto")),
            ("summary", json::s(text)),
        ])
    }

    fn contents(history: &[J]) -> Vec<String> {
        history.iter().map(|m| m.get("content").and_then(|v| v.as_str()).unwrap_or("").to_string()).collect()
    }

    #[test]
    fn generation_one_sends_the_plain_tail() {
        let messages = vec![msg("1", "user", "hello"), msg("2", "assistant", "hi")];
        let history = build_history(&messages, &HashSet::new(), 0);
        assert_eq!(contents(&history), vec!["hello", "hi"]);
    }

    #[test]
    fn a_renewal_starts_the_history_at_the_live_turn_and_skips_legacy_summaries() {
        // a transcript that still carries a legacy compaction document from before the renewal design
        let messages = vec![
            msg("1", "user", "old question"),
            msg("2", "assistant", "old answer"),
            legacy_summary("3", "## 1. Project & Goal
bug"),
            msg("4", "user", "fix the bug"),
            msg("5", "assistant", "step one"),
        ];
        // the generation starts at the live turn's prompt (index 3); the model sees the live turn
        let history = build_history(&messages, &HashSet::new(), 3);
        assert_eq!(contents(&history), vec!["fix the bug", "step one"]);
        // this turn's own assistant steps are replayed from the follow-ups, not the history
        let skip: HashSet<String> = ["5".to_string()].into_iter().collect();
        let history = build_history(&messages, &skip, 3);
        assert_eq!(contents(&history), vec!["fix the bug"]);
    }

    #[test]
    fn a_since_beyond_the_list_falls_back_to_the_whole_list() {
        let messages = vec![msg("1", "user", "hello"), msg("2", "assistant", "hi")];
        let history = build_history(&messages, &HashSet::new(), 99);
        assert_eq!(contents(&history), vec!["hello", "hi"]);
    }

    /// The core compaction guarantee, against a real store: beginning a new generation must
    /// not alter the user-visible transcript in any way — only what the history sends changes,
    /// and the compaction summary rides the system prompt.
    #[test]
    fn a_compaction_leaves_the_stored_transcript_byte_identical() {
        if std::env::var("ROMACODE_SERVER_HOME").is_err() {
            std::env::set_var("ROMACODE_SERVER_HOME", std::env::temp_dir().join("romacode-compaction-gen-test"));
        }
        std::env::set_var("ROMACODE_MEMORY", "off");
        let state = crate::AppState::new(crate::options::ServerOptions::default());
        let sid = "ses_renew_test";
        {
            let mut data = state.store.data.lock().unwrap();
            data.sessions.push(json::o(vec![("id", json::s(sid)), ("directory", json::s("/tmp/renewal-test"))]));
            data.messages.insert(
                sid.to_string(),
                vec![
                    msg("1", "user", "please analyse the failing test"),
                    msg("2", "assistant", "it fails in the meter"),
                    msg("3", "user", "now fix it"),
                ],
            );
        }
        let before = {
            let data = state.store.data.lock().unwrap();
            data.messages.get(sid).cloned().unwrap()
        };
        let (subscription_id, subscription) = state.feed.subscribe(None);
        let _ = subscription_id;

        let context = crate::context::begin_generation(state.as_ref(), sid, 2, 131_000.0, 131_072.0);

        // the stored transcript is byte-identical after the compaction
        let after = {
            let data = state.store.data.lock().unwrap();
            data.messages.get(sid).cloned().unwrap()
        };
        assert_eq!(json::to_string(&J::Arr(before.clone())), json::to_string(&J::Arr(after.clone())));
        // the generation moved and now starts at the live turn's prompt
        assert_eq!(context.generation, 2);
        assert_eq!(context.compactions, 1);
        assert_eq!(context.start_len, 2);
        // and the rebuilt history sends only the live turn
        let history = build_history(&after, &HashSet::new(), 2);
        assert_eq!(contents(&history), vec!["now fix it"]);
        let _ = subscription; // no published event is required by this guarantee
    }
}
