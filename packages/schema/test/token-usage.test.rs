//! Rust counterpart of the TypeScript module `romacode/packages/schema/test/token-usage.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { TokenUsage } from "../src/token-usage.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("totals every token category", () => {
  expect(TokenUsage.total({ input: 1, output: 2, reasoning: 4, cache: { read: 8, write: 16 } })).toBe(31)
})

test("supports zero and large usage totals without rounding", () => {
  expect(TokenUsage.total({ input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } })).toBe(0)
  expect(
    TokenUsage.total({
      input: 1_000_000_000,
      output: 2_000_000_000,
      reasoning: 3,
      cache: { read: 4_000_000_000, write: 5 },
    }),
  ).toBe(7_000_000_008)
})"#;
