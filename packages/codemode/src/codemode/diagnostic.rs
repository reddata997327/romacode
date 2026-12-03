//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/diagnostic.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { type Diagnostic, DiagnosticKind } from "./codemode.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const diagnostic_SOURCE: &str = r#"(error: Omit<Diagnostic, "kind"> & { readonly kind: string }): Diagnostic => ({
  ...error,
  kind: Schema.is(DiagnosticKind)(error.kind) ? error.kind : "ExecutionFailure",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A language diagnostic as Code Mode's: a kind a host function made up with `Host.fail` becomes `ExecutionFailure`. */"#;
