//! Worker: claims one open intent, executes it with the bounded tool loop,
//! records a fact conclusion, and completes the node (Roma: agent/worker.go,
//! rewritten for the roma agent). The loop uses roma's markup tool protocol:
//! the model answers either with `<tool_call>` blocks (parsed by
//! `tools::parse_markup`) or with plain text — the plain text is the intent's
//! conclusion. Engine tools dispatch through the agent ToolSet; the roma
//! built-ins run unchanged behind the permission gate.

use super::budget::Budget;
use super::capture::Capture;
use super::goals;
use super::provider::LlmProvider;
use super::tools::ToolSet;
use super::untrusted_boundary::wrap_tool_output;
use crate::AppState;
use crate::json;
use std::sync::Arc;

pub struct Worker<'a> {
    pub state: &'a Arc<AppState>,
    pub session_id: String,
    pub directory: String,
}

impl<'a> Worker<'a> {
    pub fn new(state: &'a Arc<AppState>, session_id: &str, directory: &str) -> Self {
        Worker {
            state,
            session_id: session_id.to_string(),
            directory: directory.to_string(),
        }
    }

    /// RunOne claims and executes at most one open intent. Returns true when
    /// an intent ran.
    pub fn run_one(&self, goal: &str) -> Result<bool, String> {
        let open = goals::open_intents(&self.session_id, 1);
        let Some(intent) = open.into_iter().next() else {
            return Ok(false);
        };
        let payload = intent
            .get("payload")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if payload.is_empty() || !goals::claim_intent(&self.session_id, &payload) {
            return Ok(false);
        }

        let mut provider = LlmProvider::new(self.state.clone(), &self.session_id);
        let mut capture = Capture::new(self.state, &self.session_id, Some(&payload), "worker");
        let mut tools = ToolSet::new(self.state, &self.session_id, &self.directory);
        let mut budget = Budget::new(24);
        let clock = super::taskclock::TaskClock::new(super::taskclock::TaskClock::DEFAULT_RUN_SECONDS);

        if provider.is_empty() {
            return self.offline_run(&payload, &mut capture);
        }

        let tool_names: Vec<String> = ToolSet::catalog().iter().map(|t| t.name.to_string()).collect();
        let system = super::promptcatalog::worker_system(goal, &payload, &tool_names);
        let mut messages: Vec<(String, String)> = vec![("user".to_string(), payload.clone())];
        let conclusion;

        loop {
            if budget.exhausted() || clock.expired() {
                conclusion = super::wrapup::summary(&messages);
                capture.step("result", "wrapup", false, &conclusion, "", 0.0, 0.0);
                break;
            }
            let reply = provider.complete(&system, &messages)?;
            budget.spend_tokens(reply.input_tokens as i64, reply.output_tokens as i64);
            budget.spend_step();
            capture.step(
                "thinking",
                "",
                false,
                &super::runinfo::trunc(&reply.text, 500),
                "",
                reply.input_tokens,
                reply.output_tokens,
            );

            let (clean_text, calls) = crate::tools::parse_markup(&reply.text);
            let calls: Vec<crate::tools::Call> = calls
                .into_iter()
                .filter(|c| !c.name.is_empty())
                .collect();
            if calls.is_empty() {
                conclusion = clean_text.trim().to_string();
                capture.step("result", "", false, &conclusion, "", 0.0, 0.0);
                break;
            }
            messages.push(("assistant".to_string(), reply.text.clone()));
            let mut results = Vec::new();
            for call in &calls {
                capture.step("tool_use", &call.name, false, &super::runinfo::trunc(&json::to_string(&call.input), 300), "", 0.0, 0.0);
                super::coverage::record_tool(&self.session_id, &payload, &call.name);
                let outcome = tools.dispatch(&call.name, &call.input);
                let (is_err, rendered) = match outcome {
                    Ok(s) => (false, s),
                    Err(e) => (true, e),
                };
                capture.step(
                    "tool_result",
                    &call.name,
                    is_err,
                    &super::runinfo::trunc(&rendered, 800),
                    "",
                    0.0,
                    0.0,
                );
                results.push(format!("[{}] {}", call.name, wrap_tool_output(&rendered)));
            }
            messages.push((
                "user".to_string(),
                format!("tool results:\n{}", results.join("\n---\n")),
            ));
        }

        if !conclusion.trim().is_empty() {
            goals::add_fact(&self.session_id, &super::runinfo::trunc(&conclusion, 2000), "worker");
        }
        goals::complete_node(&self.session_id, &payload, "done");
        Ok(true)
    }

    /// OfflineRun: deterministic intent execution without a model. Lists the
    /// workspace, records the listing as a fact, and completes the intent.
    fn offline_run(&self, payload: &str, capture: &mut Capture) -> Result<bool, String> {
        capture.step("thinking", "", false, "offline engine mode: deterministic recon", "", 0.0, 0.0);
        let tools = ToolSet::new(self.state, &self.session_id, &self.directory);
        let listing = super::filetools::list(&tools.workspace()).unwrap_or_else(|_| "(workspace unreadable)".into());
        capture.step("tool_result", "list", false, &super::runinfo::trunc(&listing, 400), "", 0.0, 0.0);
        let fact = format!("offline recon of intent `{payload}`: workspace entries: {listing}");
        goals::add_fact(&self.session_id, &super::runinfo::trunc(&fact, 2000), "worker");
        goals::complete_node(&self.session_id, payload, "done");
        Ok(true)
    }

    /// RunAll executes open intents until none remain or `max_intents` is hit
    /// (bounded; the scheduler re-enters later).
    pub fn run_all(&self, goal: &str, max_intents: usize) -> Result<usize, String> {
        let mut ran = 0usize;
        for _ in 0..max_intents {
            if !self.run_one(goal)? {
                break;
            }
            ran += 1;
        }
        Ok(ran)
    }
}

