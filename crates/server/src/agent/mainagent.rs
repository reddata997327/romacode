//! MainAgent: one human message -> model reply, grounded in the run's real
//! state (Roma: agent/mainagent.go). The reply is the operator-facing
//! answer; the exchange is recorded in the capture trail and the model's
//! steering actions (`set_goals` / `add_hint` markup calls) are executed.

use super::capture::Capture;
use super::goals;
use super::provider::LlmProvider;
use super::tools::ToolSet;
use crate::AppState;
use std::sync::Arc;

pub struct MainAgent<'a> {
    pub state: &'a Arc<AppState>,
    pub session_id: String,
    pub directory: String,
}

impl<'a> MainAgent<'a> {
    pub fn new(state: &'a Arc<AppState>, session_id: &str, directory: &str) -> Self {
        MainAgent {
            state,
            session_id: session_id.to_string(),
            directory: directory.to_string(),
        }
    }

    /// Chat handles one human message for the run and returns the reply.
    pub fn chat(&self, message: &str, goal: &str) -> Result<String, String> {
        let overview = super::coldgraph::overview(&self.session_id);
        let findings = super::finding_recorder::FindingRecorder::new(&self.session_id).list();
        let finding_lines: Vec<String> = findings
            .iter()
            .map(|f| {
                format!(
                    "- [{}] {} ({})",
                    f.get("severity").and_then(|v| v.as_str()).unwrap_or("?"),
                    f.get("name").and_then(|v| v.as_str()).unwrap_or("?"),
                    f.get("vulnclass").and_then(|v| v.as_str()).unwrap_or("?"),
                )
            })
            .collect();

        let mut provider = LlmProvider::new(self.state.clone(), &self.session_id);
        let mut capture = Capture::new(self.state, &self.session_id, None, "mainagent");

        if provider.is_empty() {
            // Offline mode: deterministic operator-facing answer.
            let reply = format!(
                "Goals: {}/{} done. Open intents: {}. Facts: {}. Findings: {}. (offline engine mode: no LLM provider configured)",
                goals::goal_state(&self.session_id).done,
                goals::goal_state(&self.session_id).total,
                goals::open_intents(&self.session_id, 200).len(),
                overview.get("facts").and_then(|v| v.as_f64()).unwrap_or(0.0),
                finding_lines.len(),
            );
            capture.step("result", "", false, &reply, "", 0.0, 0.0);
            return Ok(reply);
        }

        let system = super::promptcatalog::mainagent_system(goal);
        let grounded = format!(
            "{message}\n\n[current graph state]\n{}\n[findings]\n{}",
            crate::json::to_string(&overview),
            if finding_lines.is_empty() { "(none)".to_string() } else { finding_lines.join("\n") }
        );

        let mut tools = ToolSet::new(self.state, &self.session_id, &self.directory);
        let reply = provider.complete(&system, &[("user".to_string(), grounded)])?;
        capture.step(
            "thinking",
            "",
            false,
            &super::runinfo::trunc(&reply.text, 500),
            "",
            reply.input_tokens,
            reply.output_tokens,
        );

        // steering actions hidden in the reply execute against the registries
        let (_, calls) = crate::tools::parse_markup(&reply.text);
        for call in calls {
            if call.name == "set_goals" || call.name == "add_hint" {
                let _ = tools.dispatch(&call.name, &call.input);
            }
        }
        Ok(reply.text)
    }
}
