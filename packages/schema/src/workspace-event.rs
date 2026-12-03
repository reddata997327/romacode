//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/workspace-event.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { Event } from "./event.js"
//   import { WorkspaceID } from "./workspace-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ConnectionStatus_SOURCE: &str = r#"Schema.Struct({
  workspaceID: WorkspaceID,
  status: Schema.Literals(["connected", "connecting", "disconnected", "error"]),
}).annotate({ identifier: "WorkspaceEvent.ConnectionStatus" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ConnectionStatus = String; // original interface had only unsupported members
pub const Ready_SOURCE: &str = r#"Event.ephemeral({
  type: "workspace.ready",
  schema: {
    name: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Failed_SOURCE: &str = r#"Event.ephemeral({
  type: "workspace.failed",
  schema: {
    message: Schema.String,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Status_SOURCE: &str = r#"Event.ephemeral({
  type: "workspace.status",
  schema: ConnectionStatus.fields,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Definitions_SOURCE: &str = r#"Event.inventory(Ready, Failed, Status)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
