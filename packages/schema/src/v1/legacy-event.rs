//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/v1/legacy-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ephemeral, inventory } from "../event.js"
//   import { SessionID } from "../session-id.js"
//   import { SessionV1 } from "./session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const CommandExecuted_SOURCE: &str = r#"ephemeral({
  type: "command.executed",
  schema: {
    name: Schema.String,
    sessionID: SessionID,
    arguments: Schema.String,
    messageID: SessionV1.MessageID,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"inventory(CommandExecuted)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
