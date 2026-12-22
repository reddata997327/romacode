//! Isolation level of a bounded run (Roma: server/isolation.rs +
//! isolation_unix/other, merged). Roma runs commands through the builtin
//! bash tool in the session directory; the isolation level describes what
//! the run can touch: `workspace` (default) or `full`.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Isolation {
    /// confined to the session workspace (default)
    Workspace,
    /// the host is reachable (only when the operator starts the engine with
    /// ROMA_ENGINE_ISOLATION=full)
    Full,
}

pub fn current() -> Isolation {
    match std::env::var("ROMA_ENGINE_ISOLATION").as_deref() {
        Ok("full") => Isolation::Full,
        _ => Isolation::Workspace,
    }
}
