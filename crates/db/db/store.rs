// Rust-only structural module (see AUDIT-RUST-PORT.md). The Go tree keeps the
// equivalent row structs unexported inside the db package; the port needs them
// shared across agent/server, so they live here.
// STATUS: real implementation.
//! Shared row types for the live engine (tasks, nodes, findings, activity,
//! llm records, conversations).

/// Task mirrors the `tasks` table row.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Task {
    pub id: i64,
    pub name: String,
    pub description: String,
    pub goal: String,
    pub exploration_id: i64,
    pub status: String,
    pub paused: bool,
    pub queued: bool,
    pub llm_profile_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

/// Node mirrors one `exploration_nodes` row (goal/intent/fact/finding/hint).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Node {
    pub id: i64,
    pub exploration_id: i64,
    pub kind: String,
    pub payload: String,
    pub priority: i64,
    pub state: String,
    pub origin: String,
    pub owner: String,
    pub created_at: String,
    pub updated_at: String,
}

/// Finding mirrors the `findings` table row.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Finding {
    pub id: i64,
    pub task_id: i64,
    pub node_id: Option<i64>,
    pub vulnclass: String,
    pub name: String,
    pub severity: String,
    pub summary: String,
    pub evidence: String,
    pub worker: String,
    pub status: String,
    pub report: String,
    pub created_at: String,
}

/// Activity mirrors one `activity` row (a session execution step).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Activity {
    pub id: i64,
    pub exploration_id: i64,
    pub node_id: Option<i64>,
    pub worker: String,
    pub kind: String,
    pub tool: String,
    pub is_error: bool,
    pub summary: String,
    pub detail: String,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub created_at: String,
}

/// LlmRecord mirrors one `llm_records` row (llmrec telemetry).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LlmRecord {
    pub id: i64,
    pub ts: String,
    pub model: String,
    pub profile_name: String,
    pub session_id: String,
    pub task_id: String,
    pub worker: String,
    pub latency_ms: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub status: String,
    pub error: String,
}

/// Conversation mirrors one `conversations` row (chat with the main agent).
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct Conversation {
    pub id: i64,
    pub agent_key: String,
    pub title: String,
    pub task_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

impl Task {
    pub fn is_finished(&self) -> bool {
        matches!(self.status.as_str(), "done" | "failed" | "timeout")
    }
}

impl Node {
    pub fn is_open_intent(&self) -> bool {
        self.kind == "intent" && !matches!(self.state.as_str(), "deleted" | "done" | "superseded")
    }
}
