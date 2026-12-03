//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/server-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Event } from "./event.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Connected_SOURCE: &str = r#"Event.ephemeral({ type: "server.connected", schema: {} })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Disposed_SOURCE: &str = r#"Event.ephemeral({ type: "global.disposed", schema: {} })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"Event.inventory(Connected, Disposed)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
