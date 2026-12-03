//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/index.tsx`.
//!
//! Package entry point: re-exports the public TUI surface.
//!
// Original imports (mapped to crate modules):
//   export { run, type TuiInput } from "./app"
//   export { LogProvider, useLog, type LogLevel, type LogSink, type LogTags } from "./context/log"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub use crate::app::{run, TuiInput};

pub use crate::context::log::{LogProvider, LogLevel, LogSink, LogTags};
/// `useLog()` - reactive log accessor.
pub use crate::context::log::use_log as useLog;
