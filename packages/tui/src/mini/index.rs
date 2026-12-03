//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { runInteractiveDeferredMode, type RunDeferredInput } from "./runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type MiniFrontendInput = RunDeferredInput; // original: type MiniFrontendInput = RunDeferredInput
// Original TypeScript signature (async in the original, returns Promise<void>).
pub fn runMiniFrontend(_input: MiniFrontendInput) {
    // await runInteractiveDeferredMode(input)
}
