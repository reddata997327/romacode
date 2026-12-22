// Ported from `db/constants.go`.
// STATUS: real implementation.
//! Exploration node kinds and node states (exploration_nodes.kind / .state).

pub const KIND_BEGIN: &str = "begin"; // DEPRECATED: legacy task root
pub const KIND_GOAL: &str = "goal"; // a task objective
pub const KIND_INTENT: &str = "intent"; // an exploration direction (planner-generated)
pub const KIND_FACT: &str = "fact"; // a worker's exploration result/conclusion
pub const KIND_FINDING: &str = "finding"; // a confirmed vulnerability
pub const KIND_HINT: &str = "hint";
pub const KIND_DIGEST: &str = "digest"; // a compressed fold of cold intents/facts

pub const STATE_DIGEST_ACTIVE: &str = "active";
pub const STATE_DIGEST_SUPERSEDED: &str = "superseded";

/// StateOrigin marks the task root fact seeded at task creation.
pub const STATE_ORIGIN: &str = "origin";

/// StateIntentDeleted marks an intent soft-deleted by the user.
pub const STATE_INTENT_DELETED: &str = "deleted";

pub const STATE_NEW: &str = "new";
pub const STATE_RUNNING: &str = "running";
pub const STATE_DONE: &str = "done";
pub const STATE_CONFIRMED: &str = "confirmed";
pub const STATE_BLOCKED: &str = "blocked";

/// Task statuses (tasks.status).
pub const TASK_CREATED: &str = "created";
pub const TASK_RUNNING: &str = "running";
pub const TASK_PAUSED: &str = "paused";
pub const TASK_DONE: &str = "done";
pub const TASK_FAILED: &str = "failed";
pub const TASK_TIMEOUT: &str = "timeout";

pub const TASK_STATUSES: [&str; 6] = [
    TASK_CREATED, TASK_RUNNING, TASK_PAUSED, TASK_DONE, TASK_FAILED, TASK_TIMEOUT,
];

/// Exploration statuses (explorations.status).
pub const EXPL_OPEN: &str = "open";
pub const EXPL_ACHIEVED: &str = "achieved";
pub const EXPL_FAILED: &str = "failed";

/// Worker name reserved for the planner.
pub const WORKER_PLANNER: &str = "planner";
/// Worker name reserved for the human-facing main agent.
pub const WORKER_MAINAGENT: &str = "mainagent";

/// Activity kinds (activity.kind): a session execution step.
pub const ACT_THINKING: &str = "thinking";
pub const ACT_TOOL_USE: &str = "tool_use";
pub const ACT_TOOL_RESULT: &str = "tool_result";
pub const ACT_TEXT: &str = "text";
pub const ACT_RESULT: &str = "result";
pub const ACT_ERROR: &str = "error";
