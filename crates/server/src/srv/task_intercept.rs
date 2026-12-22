//! Task intercept (Roma: server/task_intercept.rs): the intercept queue of
//! one task's session (see `intercept.rs`); the task-level entry points.

pub fn park(session: &str, tool: &str, args: &romacode_server::json::J) -> usize {
    super::intercept::park(session, tool, args)
}

pub fn summary(session: &str) -> String {
    super::intercept_pending_summary::summary(session)
}
