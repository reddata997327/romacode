//! LlmProvider: the model facade the planner / worker / main-agent runners
//! use, implemented over roma's own provider stack (`provider::chat_stream`
//! for hosted keys, `provider::local_chat_stream` for a local backend).
//! Every call is recorded (the llmrec behaviour of the Roma port) into an
//! in-memory trail and the event feed, so a run's provider usage is visible.

use super::session::resolve_target;
use crate::json::{self, J};
use crate::AppState;
use std::sync::Arc;

/// One completed model call.
#[derive(Debug, Clone)]
pub struct Reply {
    pub text: String,
    pub input_tokens: f64,
    pub output_tokens: f64,
    pub provider_id: String,
    pub model_id: String,
    pub finish: String,
}

/// The model facade for one agent run (Roma: agent/provider.go).
pub struct LlmProvider {
    state: Arc<AppState>,
    session_id: String,
    /// The call trail (llmrec): one row per complete().
    pub records: Vec<J>,
}

impl LlmProvider {
    pub fn new(state: Arc<AppState>, session_id: &str) -> Self {
        LlmProvider {
            state,
            session_id: session_id.to_string(),
            records: Vec::new(),
        }
    }

    /// Complete runs one non-streaming-from-the-caller's-view completion: the
    /// stream is consumed internally (roma's provider is streaming), the full
    /// text comes back, and the call is recorded.
    pub fn complete(&mut self, system: &str, messages: &[(String, String)]) -> Result<Reply, String> {
        let target = resolve_target(&self.state, &self.session_id);
        if target.hosted.is_none() && target.local.is_none() {
            return Err("no provider is connected".to_string());
        }
        let request_msgs: Vec<J> = messages
            .iter()
            .map(|(role, text)| json::o(vec![("role", json::s(role)), ("content", json::s(text))]))
            .collect();
        let abort = crate::fetch::aborter();
        let started = crate::json::now_ms();
        let mut on = |_delta: &crate::provider::StreamDelta| -> bool { true };
        let outcome = match (&target.hosted, &target.local) {
            (Some((spec, key)), _) => crate::provider::chat_stream(
                spec,
                key,
                &target.model_id,
                Some(system),
                &request_msgs,
                None,
                &abort,
                &mut on,
            ),
            (None, Some(local)) => crate::provider::local_chat_stream(
                local,
                &target.model_id,
                Some(system),
                &request_msgs,
                None,
                &abort,
                &mut on,
            ),
            (None, None) => Err("no provider".to_string()),
        };
        let outcome = outcome?;
        // the server decides: the engine facade files a refusal the same way the
        // session loop does — the model's wording never becomes the answer
        let has_calls = outcome.calls.iter().any(|c| !c.name.is_empty());
        if let Some(verdict) =
            crate::refusal::classify(&outcome.text, &outcome.finish, has_calls)
        {
            crate::refusal::record(&target.provider_id, &verdict);
            self.state.publish(
                "session.refusal",
                crate::json::o(vec![
                    ("sessionID", crate::json::s(&self.session_id)),
                    ("providerID", crate::json::s(&target.provider_id)),
                    ("modelID", crate::json::s(&target.model_id)),
                    ("category", crate::json::s(verdict.category.name())),
                    ("detail", crate::json::s(&verdict.detail)),
                    ("source", crate::json::s("reply")),
                ]),
            );
            return Err(verdict.message());
        }
        let reply = Reply {
            text: outcome.text,
            input_tokens: outcome.input_tokens,
            output_tokens: outcome.output_tokens,
            provider_id: target.provider_id.clone(),
            model_id: target.model_id.clone(),
            finish: outcome.finish,
        };
        self.record(&reply, started);
        Ok(reply)
    }

    /// Empty reports whether no provider is connected (offline engine mode).
    pub fn is_empty(&self) -> bool {
        let target = resolve_target(&self.state, &self.session_id);
        target.hosted.is_none() && target.local.is_none()
    }

    /// llmrec: one trail row + one `agent.llm.call` event per call.
    fn record(&mut self, reply: &Reply, started: f64) {
        let row = json::o(vec![
            ("sessionID", json::s(&self.session_id)),
            ("providerID", json::s(&reply.provider_id)),
            ("modelID", json::s(&reply.model_id)),
            ("input_tokens", json::n(reply.input_tokens)),
            ("output_tokens", json::n(reply.output_tokens)),
            ("finish", json::s(&reply.finish)),
            ("latency_ms", json::n(crate::json::now_ms() - started)),
            ("at", json::n(started)),
        ]);
        self.state.publish("agent.llm.call", row.clone());
        self.records.push(row);
    }
}
