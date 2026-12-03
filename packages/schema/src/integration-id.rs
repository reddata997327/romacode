//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/integration-id.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const IntegrationID_SOURCE: &str = r#"Schema.String.pipe(
  Schema.brand("Integration.ID"),
  Schema.annotate({ identifier: "Integration.ID" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type IntegrationID = String /* typeof IntegrationID.Type */; // original: type IntegrationID = typeof IntegrationID.Type
pub const IntegrationMethodID_SOURCE: &str = r#"Schema.String.pipe(
  Schema.brand("Integration.MethodID"),
  Schema.annotate({ identifier: "Integration.MethodID" }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type IntegrationMethodID = String /* typeof IntegrationMethodID.Type */; // original: type IntegrationMethodID = typeof IntegrationMethodID.Type
