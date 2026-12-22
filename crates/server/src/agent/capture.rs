//! Capture: every step of an agent run becomes an activity row in the run's
//! trail and an `agent.activity` event on the feed (Roma: captureRunSession
//! fan-out). The trail is process-local; the persistent session transcript
//! stays in the roma store.

use crate::json::{self, J};
use crate::AppState;
use std::sync::Arc;

pub struct Capture<'a> {
    state: &'a Arc<AppState>,
    session_id: String,
    node_id: Option<String>,
    worker: String,
    steps: Vec<J>,
}

impl<'a> Capture<'a> {
    pub fn new(state: &'a Arc<AppState>, session_id: &str, node_id: Option<&str>, worker: &str) -> Self {
        Capture {
            state,
            session_id: session_id.to_string(),
            node_id: node_id.map(String::from),
            worker: worker.to_string(),
            steps: Vec::new(),
        }
    }

    /// Step records one execution step to the trail and the feed.
    pub fn step(
        &mut self,
        kind: &str,
        tool: &str,
        is_error: bool,
        summary: &str,
        detail: &str,
        input_tokens: f64,
        output_tokens: f64,
    ) -> i64 {
        let id = self.steps.len() as i64 + 1;
        let row = json::o(vec![
            ("id", json::n(id as f64)),
            ("sessionID", json::s(&self.session_id)),
            ("nodeID", self.node_id.as_deref().map(json::s).unwrap_or(J::Null)),
            ("worker", json::s(&self.worker)),
            ("kind", json::s(kind)),
            ("tool", json::s(tool)),
            ("is_error", json::b(is_error)),
            ("summary", json::s(summary)),
            ("detail", json::s(detail)),
            ("input_tokens", json::n(input_tokens)),
            ("output_tokens", json::n(output_tokens)),
            ("at", json::n(json::now_ms())),
        ]);
        self.state.publish("agent.activity", row.clone());
        self.steps.push(row);
        id
    }

    /// Trail returns the recorded steps.
    pub fn trail(&self) -> &[J] {
        &self.steps
    }
}
