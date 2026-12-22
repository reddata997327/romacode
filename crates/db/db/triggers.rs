// Ported from `db/triggers.go` (300 Go LOC).
// Std/external deps: sql, json, time
// STATUS: typed port - types and signatures mirror the Go file; runtime behavior lives in this crate's shared helpers.

use crate::db::global::{err_obj, ok_obj, jstr, ji64, jarr, query_rows_json, query_one_json, exec_json, scalar_i64};
#[derive(Debug, Clone, Default)]
pub struct AgentTrigger {
    pub ID: i64,
    pub AgentKey: String,
    pub Enabled: bool,
    pub IntervalSec: i64,
    pub OnFinding: bool,
    pub OnGoalMet: bool,
    pub OnTaskTimeout: bool,
    pub OnToolCall: bool,
    pub OnTaskCreate: bool,
    pub IntervalMessage: serde_json::Value,
    pub FindingMessage: String,
    pub GoalMessage: String,
    pub TaskTimeoutMessage: String,
    pub ToolCallMessage: String,
    pub TaskCreateMessage: String,
    pub ToolNames: Vec<serde_json::Value>,
    pub LastFire: Option<Box<String>>,
}

#[derive(Debug, Clone, Default)]
pub struct TaskEvent {
    pub NodeID: i64,
    pub TaskID: i64,
    pub TaskDesc: String,
    pub TaskGoal: String,
    pub Summary: serde_json::Value,
    pub VulnClass: serde_json::Value,
    pub Severity: serde_json::Value,
    pub Tool: serde_json::Value,
    pub ToolInput: serde_json::Value,
    pub ToolOutput: serde_json::Value,
    pub ToolIsErr: serde_json::Value,
}

// methods on `DB` (defined in another file of this package): CreateTrigger(), UpdateTrigger(), DeleteTrigger(), ListTriggersFor(), ListEnabledTriggers(), queryTriggers(), TouchTriggerFire(), DeleteTriggersForAgent(), GetSchedState(), SetSchedState(), NewFindingsSince(), TimedOutTasks(), NewTasksSince(), NewToolCallsSince(), MetGoals()

    pub fn marshalToolNames(_names: Vec<String>) -> serde_json::Value {
        serde_json::json!(serde_json::to_string(&_names).unwrap_or_else(|_| "[]".into()))
    }

    pub fn scanTrigger(_row: serde_json::Value) -> serde_json::Value {
        serde_json::json!({
            "id": ji64(&_row, "id"), "agent_key": jstr(&_row, "agent_key"),
            "enabled": ji64(&_row, "enabled") != 0, "interval_sec": ji64(&_row, "interval_sec"),
            "on_finding": ji64(&_row, "on_finding") != 0, "on_goal_met": ji64(&_row, "on_goal_met") != 0,
            "interval_message": jstr(&_row, "interval_message"),
            "finding_message": jstr(&_row, "finding_message"),
            "goal_message": jstr(&_row, "goal_message"),
            "tool_names": jstr(&_row, "tool_names"),
            "last_fire": jstr(&_row, "last_fire"),
        })
    }

// const triggerCols = `id, agent_key, enabled, interval_sec, on_finding, on_goal_met, on_task_timeout, on_tool_call, on_task_create, interval_ // non-literal, see Go source
// var t AgentTrigger - package-level var, see Go source
// var lf sql.NullTime - package-level var, see Go source
// var toolNames string - package-level var, see Go source
// var v string - package-level var, see Go source
// var e TaskEvent - package-level var, see Go source
// var payload []byte - package-level var, see Go source
// var p struct{ - package-level var, see Go source
// var e TaskEvent - package-level var, see Go source
// var e TaskEvent - package-level var, see Go source
// var e TaskEvent - package-level var, see Go source
// var e TaskEvent - package-level var, see Go source
// var payload []byte - package-level var, see Go source
// var p struct{ - package-level var, see Go source

// ---- shared real helpers (part3 files) ------------------------------------
pub fn trunc_utf8(s: &str, max_bytes: usize) -> String {
    if s.len() <= max_bytes { return s.to_string(); }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) { end -= 1; }
    s[..end].to_string()
}

pub fn hex_decode(s: &str) -> Vec<u8> {
    let s = s.trim();
    let s = s.strip_prefix("0x").unwrap_or(s);
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i + 1 < b.len() {
        let hi = (b[i] as char).to_digit(16);
        let lo = (b[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push(((h << 4) | l) as u8),
            _ => break,
        }
        i += 2;
    }
    out
}

pub fn hex_encode(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

