//! Assembly: the pieces a runner run assembles before it starts — the
//! deferred info block (skill notes + tool notes) and the guarded tool
//! wrapper that runs pre/post hooks around a dispatch
//! (Roma: agent/assembly.go).

use super::tools::ToolSet;
use crate::json::{self, J};

/// DeferredInfo: what the runner assembles for a run besides the system text.
#[derive(Debug, Clone, Default)]
pub struct DeferredInfo {
    /// Skill notes pulled from the session's loaded skills (name + summary).
    pub skill_notes: Vec<J>,
    /// Tool notes: catalog lines of the engine tools.
    pub tool_notes: Vec<J>,
}

impl DeferredInfo {
    pub fn build(session_id: &str) -> Self {
        let tool_notes = ToolSet::catalog()
            .iter()
            .map(|t| {
                json::o(vec![
                    ("name", json::s(t.name)),
                    ("description", json::s(t.description)),
                ])
            })
            .collect();
        DeferredInfo {
            skill_notes: super::deferred::skill_notes(session_id),
            tool_notes,
        }
    }

    /// The rendered block for the runner prompt (structure text).
    pub fn render(&self) -> String {
        let mut out = String::new();
        if !self.skill_notes.is_empty() {
            out.push_str("loaded skills:\n");
            for s in &self.skill_notes {
                out.push_str(&format!(
                    "- {} {}\n",
                    s.get("name").and_then(|v| v.as_str()).unwrap_or("?"),
                    s.get("description").and_then(|v| v.as_str()).unwrap_or("")
                ));
            }
        }
        out.push_str("engine tools:\n");
        for t in &self.tool_notes {
            out.push_str(&format!(
                "- {} {}\n",
                t.get("name").and_then(|v| v.as_str()).unwrap_or("?"),
                t.get("description").and_then(|v| v.as_str()).unwrap_or("")
            ));
        }
        out
    }
}

/// GuardedTool: pre/post hooks around one dispatch (the engine's guarded tool
/// shape; here the hooks are the coverage counter and the poll detector).
pub struct GuardedTool<'a, 'b> {
    pub inner: &'a mut ToolSet<'b>,
    pub detector: super::antipoll::PollLoopDetector,
}

impl<'a, 'b> GuardedTool<'a, 'b> {
    pub fn new(inner: &'a mut ToolSet<'b>) -> Self {
        GuardedTool {
            inner,
            detector: super::antipoll::PollLoopDetector::new(),
        }
    }

    /// Dispatch with the hooks: records coverage, flags poll loops.
    pub fn dispatch(&mut self, intent: &str, name: &str, args: &J) -> Result<String, String> {
        if let Some(note) = self.detector.on_tool_call(name, args) {
            return Err(note);
        }
        super::coverage::record_tool(&self.inner.session_id, intent, name);
        self.inner.dispatch(name, args)
    }
}
