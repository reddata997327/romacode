//! Engine constants (Roma: db/constants.rs): node kinds, node states, task
//! statuses, exploration states, activity kinds.

pub const KIND_BEGIN: &str = "begin"; // DEPRECATED: legacy task root
pub const KIND_GOAL: &str = "goal"; // a task objective
pub const KIND_INTENT: &str = "intent"; // an exploration direction (planner-generated)
pub const KIND_FACT: &str = "fact"; // a worker's exploration result/conclusion
pub const KIND_FINDING: &str = "finding"; // a confirmed finding
pub const KIND_HINT: &str = "hint";
pub const KIND_DIGEST: &str = "digest"; // a compressed fold of cold intents/facts

pub const STATE_DIGEST_ACTIVE: &str = "active";
pub const STATE_DIGEST_SUPERSEDED: &str = "superseded";
pub const STATE_ORIGIN: &str = "origin";
pub const STATE_INTENT_DELETED: &str = "deleted";
pub const STATE_NEW: &str = "new";
pub const STATE_RUNNING: &str = "running";
pub const STATE_DONE: &str = "done";
pub const STATE_CONFIRMED: &str = "confirmed";
pub const STATE_BLOCKED: &str = "blocked";

pub const TASK_CREATED: &str = "created";
pub const TASK_RUNNING: &str = "running";
pub const TASK_PAUSED: &str = "paused";
pub const TASK_DONE: &str = "done";
pub const TASK_FAILED: &str = "failed";
pub const TASK_TIMEOUT: &str = "timeout";

pub const TASK_STATUSES: [&str; 6] = [
    TASK_CREATED,
    TASK_RUNNING,
    TASK_PAUSED,
    TASK_DONE,
    TASK_FAILED,
    TASK_TIMEOUT,
];

pub const EXPL_OPEN: &str = "open";
pub const EXPL_ACHIEVED: &str = "achieved";
pub const EXPL_FAILED: &str = "failed";

pub const WORKER_PLANNER: &str = "planner";
pub const WORKER_MAINAGENT: &str = "mainagent";

pub const ACT_THINKING: &str = "thinking";
pub const ACT_TOOL_USE: &str = "tool_use";
pub const ACT_TOOL_RESULT: &str = "tool_result";
pub const ACT_RESULT: &str = "result";
