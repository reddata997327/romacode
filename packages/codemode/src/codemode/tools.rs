//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/tools.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Namespace } from "./namespace.js"
//   import type { Tool } from "./tool.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Tools = String /* never> = {
  readonly [name: string]: Tool<R> | Namespace<R> | Tools<R>
} */; // original: type Tools = never> = {
  readonly [name: string]: Tool<R> | Namespace<R> | Tools<R>
}
