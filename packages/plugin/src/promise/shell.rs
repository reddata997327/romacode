//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/promise/shell.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Hooks } from "./registration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellCreateBefore {
    pub command: String,
    pub cwd: String,
    pub timeout: f64,
    pub shell: String,
    pub env: String /* Record<string, string | undefined> */,
}
pub type ShellHooks = String; // original interface had only unsupported members
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ShellDomain {
    pub hook: String /* Hooks<ShellHooks> */,
}
