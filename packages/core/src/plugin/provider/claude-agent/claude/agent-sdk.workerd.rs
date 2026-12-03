//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/claude-agent/claude/agent-sdk.workerd.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export type * from "@anthropic-ai/claude-agent-sdk"

// workerd cannot spawn the claude process, and the Claude Agent plugin skips itself there.
throw new Error("The Claude Agent SDK is unavailable on the workerd runtime")"#;
