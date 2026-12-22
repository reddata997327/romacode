//! Untrusted prompt tail: the conversation-level framing appended to runner
//! system prompts (Roma: agent/untrusted_prompt.go → prompt.rs
//! `untrusted_content_tail`). Kept as its own module so the runners can pull
//! the tail from here.

pub use super::promptcatalog::untrusted_content_tail;

/// The tail for runner prompts that read tool output.
pub fn tail() -> String {
    untrusted_content_tail("x")
}
