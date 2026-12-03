//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/instruction-entry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Key_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^[a-z0-9][a-z0-9._-]*$/u)).annotate({
  identifier: "InstructionEntry.Key",
  description: "Instruction entry key (lowercase alphanumerics plus . _ -)",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Key = String /* typeof Key.Type */; // original: type Key = typeof Key.Type
pub const Info_SOURCE: &str = r#"Schema.Struct({
  key: Key,
  value: Schema.Json.annotate({ description: "JSON value attached to the session's instructions" }),
}).annotate({ identifier: "InstructionEntry.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String; // original interface had only unsupported members
pub const Snapshot_SOURCE: &str = r#"Schema.Array(
  Schema.Struct({
    ...Info.fields,
    removed: Schema.Boolean,
  }),
).annotate({ identifier: "InstructionEntry.Snapshot" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Snapshot = String /* typeof Snapshot.Type */; // original: type Snapshot = typeof Snapshot.Type
pub const MaxValueBytes_SOURCE: &str = r#"256 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct ValueTooLargeError {
}

impl ValueTooLargeError {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Slash-free client-facing key for one API-managed instruction entry. The server
 * derives the namespaced Instructions key as `api/<key>`, keeping the
 * `api/*` namespace enforced by construction.
 */


,
  { httpApiStatus: 413 },
) {}"#;
