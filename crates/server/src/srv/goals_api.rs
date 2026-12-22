//! Goal API re-exports (Roma: server/goals_api.rs): the goal endpoints live
//! in `tasks.rs`; these keep the Roma file name.

pub use super::tasks::{list_goals, set_goals};
