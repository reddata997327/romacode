//! Planner: one planning round reads the run's state, decomposes the goal
//! into intents via the model, and writes intent nodes (Roma:
//! agent/planner.go). Skips when open intents already exist (the dedup
//! gate); offline mode (no provider) seeds deterministic recon intents so a
//! run still makes progress.

use super::capture::Capture;
use super::goals;
use super::provider::LlmProvider;
use crate::AppState;
use crate::json::J;
use std::sync::Arc;

pub struct Planner<'a> {
    pub state: &'a Arc<AppState>,
    pub session_id: String,
}

impl<'a> Planner<'a> {
    pub fn new(state: &'a Arc<AppState>, session_id: &str) -> Self {
        Planner {
            state,
            session_id: session_id.to_string(),
        }
    }

    /// Plan runs one planning round. Returns the number of new intents.
    pub fn plan(&self, goal: &str) -> Result<usize, String> {
        // dedup gate: with open intents there is nothing to plan
        if !goals::open_intents(&self.session_id, 1).is_empty() {
            return Ok(0);
        }

        let goal_text = {
            let state = goals::goal_state(&self.session_id);
            if state.total == 0 {
                goals::set_goals(&self.session_id, &[goal.to_string()], "human");
                goal.to_string()
            } else {
                goal.to_string()
            }
        };

        let mut provider = LlmProvider::new(self.state.clone(), &self.session_id);
        let mut capture = Capture::new(self.state, &self.session_id, None, "planner");
        let system = super::promptcatalog::planner_system(&goal_text);

        let text = if provider.is_empty() {
            // Offline fallback plan: two deterministic recon intents
            super::promptcatalog::offline_plan()
        } else {
            let reply = provider.complete(&system, &[(
                "user".to_string(),
                format!(
                    "Goal: {goal_text}\nGraph state: {}",
                    json_to_text(&super::coldgraph::overview(&self.session_id))
                ),
            )])?;
            capture.step(
                "thinking",
                "",
                false,
                &super::runinfo::trunc(&reply.text, 500),
                "",
                reply.input_tokens,
                reply.output_tokens,
            );
            reply.text
        };

        self.write_intents(&text)
    }

    /// write_intents parses the planner JSON and inserts intent nodes. When
    /// the planner answers `{"achieved": true}` every goal node is marked done.
    fn write_intents(&self, text: &str) -> Result<usize, String> {
        let parsed = extract_json(text).and_then(|s| crate::json::parse(&s).ok());
        if let Some(ref v) = parsed {
            if v.get("achieved").and_then(|a| a.as_bool()).unwrap_or(false) {
                for intent in goals::open_intents(&self.session_id, 200) {
                    if let Some(p) = intent.get("payload").and_then(|v| v.as_str()) {
                        goals::complete_node(&self.session_id, p, "done");
                    }
                }
                return Ok(0);
            }
        }
        let mut n = 0usize;
        if let Some(items) = parsed
            .as_ref()
            .and_then(|v| v.get("intents"))
            .and_then(|i| i.as_arr())
        {
            for it in items {
                let intent = it.get("intent").and_then(|v| v.as_str()).unwrap_or("");
                if intent.trim().is_empty() {
                    continue;
                }
                let prio = it
                    .get("priority")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(5.0)
                    .clamp(1.0, 10.0) as i64;
                goals::add_intent(&self.session_id, intent, prio, "planner");
                n += 1;
            }
        }
        if n == 0 {
            // unparseable planner output -> one safe fallback intent
            let fallback = super::runinfo::trunc(&text.replace('\n', " "), 400);
            goals::add_intent(
                &self.session_id,
                &format!("Investigate the task goal and record facts (planner fallback: {fallback})"),
                5,
                "planner-fallback",
            );
            n = 1;
        }
        Ok(n)
    }
}

fn json_to_text(v: &J) -> String {
    crate::json::to_string(v)
}

/// extract_json finds the first balanced JSON object in a model reply.
pub fn extract_json(text: &str) -> Option<String> {
    let start = text.find('{')?;
    let bytes = text.as_bytes();
    let mut depth = 0i32;
    let mut in_str = false;
    let mut esc = false;
    for (i, &b) in bytes.iter().enumerate().skip(start) {
        if esc {
            esc = false;
            continue;
        }
        match b {
            b'\\' if in_str => esc = true,
            b'"' => in_str = !in_str,
            b'{' if !in_str => depth += 1,
            b'}' if !in_str => {
                depth -= 1;
                if depth == 0 {
                    return Some(text[start..=i].to_string());
                }
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extract_json_balanced() {
        let t = "noise {\"a\":{\"b\":1}} tail";
        assert_eq!(extract_json(t).unwrap(), "{\"a\":{\"b\":1}}");
        assert_eq!(extract_json("no json here"), None);
    }
}
