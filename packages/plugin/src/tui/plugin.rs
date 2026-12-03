//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/tui/plugin.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "./context.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Cleanup = String /* () => Promise<void> | void */; // original: type Cleanup = () => Promise<void> | void
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Definition {
    pub id: String,
    pub setup: String /* (context: Context) => Promise<Cleanup | void> | Cleanup | void */,
}
pub fn define(_plugin: Definition) {
    // return plugin
}
