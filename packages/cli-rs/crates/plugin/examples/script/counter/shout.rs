//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/crates/plugin/examples/script/counter/shout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Fence, Fenced, Read } from "romacode:plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Fenced).
pub fn shout(__read: Read, _fence: Fence) {
    // const lines = fence.code
    //     .split("\n")
    //     .filter((line) => line.length > 0)
    //     .map((line) => [{ text: line.toUpperCase(), bold: true }])
    //   return { type: "lines", lines }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The `shout` fence: each line of the block in capitals, bold. A module of its own, which `init.ts` imports."#;
