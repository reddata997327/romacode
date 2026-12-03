//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/session-metadata.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SessionMetadata_SOURCE: &str = r#"Schema.Record(Schema.String, Schema.Json).annotate({
  identifier: "Session.Metadata",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type SessionMetadata = String /* typeof SessionMetadata.Type */; // original: type SessionMetadata = typeof SessionMetadata.Type

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Host-supplied session annotations, durable and opaque to core. Keys are
 * arbitrary; values must be JSON-serializable. Children and forks inherit
 * the parent's current metadata unless the creator supplies its own.
 */"#;
