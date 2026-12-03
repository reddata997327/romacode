//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/instruction.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Key_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^[a-z0-9][a-z0-9._-]*\/[a-z0-9][a-z0-9._/-]*$/u)).pipe(
  Schema.brand("Instruction.Key"),
  Schema.annotate({ identifier: "Instruction.Key" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Key = String /* typeof Key.Type */; // original: type Key = typeof Key.Type
pub const Hash_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^[a-f0-9]{64}$/u)).pipe(
  Schema.brand("Instruction.Hash"),
  Schema.annotate({ identifier: "Instruction.Hash" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Hash = String /* typeof Hash.Type */; // original: type Hash = typeof Hash.Type
pub const Values_SOURCE: &str = r#"Schema.Record(Key, Hash)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Values = String /* Readonly<Record<string, Hash>> */; // original: type Values = Readonly<Record<string, Hash>>
pub const Removed_SOURCE: &str = r#"Schema.Literal("removed")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Removed = String /* typeof Removed.Type */; // original: type Removed = typeof Removed.Type
pub const removed_SOURCE: &str = r#"Removed.make("removed")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Delta_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Union([Hash, Removed]))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Delta = String /* typeof Delta.Type */; // original: type Delta = typeof Delta.Type
