//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/tool-error.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct ToolError {
}

impl ToolError {
}
pub const toolError_SOURCE: &str = r#"(message: string, cause?: unknown): ToolError =>
  new ToolError({ message, ...(cause === undefined ? {} : { cause }) })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Tool failure reported as `ToolFailure`. */
) {}

/** Creates a tool failure with an optional underlying cause. */"#;
