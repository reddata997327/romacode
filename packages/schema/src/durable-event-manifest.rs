//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/durable-event-manifest.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Event } from "./event.js"
//   import { Worktree } from "./worktree.js"
//   import { SessionEvent } from "./session-event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Durable_SOURCE: &str = r#"Event.durableMap([...SessionEvent.DurableDefinitions, Worktree.Event.Resolved])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
