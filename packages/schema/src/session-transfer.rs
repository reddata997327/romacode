//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-transfer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Session } from "./session.js"
//   import { SessionMessage } from "./session-message.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Data = String; // original interface had only unsupported members
pub const Data_SOURCE: &str = r#"Schema.Struct({
  info: Session.Info,
  messages: Schema.Array(SessionMessage.Info),
}).annotate({ identifier: "SessionTransfer.Data" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
