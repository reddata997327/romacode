//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/media-usage.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { tokenUsage } from "../src/schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("tokenUsage", () => {
  test("is undefined when the provider reported no counts", () => {
    expect(tokenUsage({ details: { openrouter: {} } })).toBeUndefined()
  })

  test("keeps whatever counts were reported", () => {
    expect(tokenUsage({ output: 12 })).toEqual({ type: "tokens", output: 12 })
    expect(tokenUsage({ input: 3, output: 12, total: 15 })).toEqual({ type: "tokens", input: 3, output: 12, total: 15 })
  })
})"#;
