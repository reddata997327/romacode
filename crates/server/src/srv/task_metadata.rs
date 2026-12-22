//! Task metadata + steering endpoints (Roma: server/task_metadata.rs).
//! The implementations live in `task_control.rs` (one handler module set);
//! these re-exports keep the Roma file names.

pub use super::task_control::{activity, intents, metadata};
