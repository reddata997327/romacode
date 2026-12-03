//! Rust counterpart of the TypeScript module `romacode/packages/util/src/bom.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Bom } from "./bom.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test.each([
  { prefix: "", bom: false, expected: undefined },
  { prefix: "", bom: true, expected: "\uFEFF" },
  { prefix: "\uFEFF", bom: false, expected: "" },
  { prefix: "\uFEFF", bom: true, expected: undefined },
  { prefix: "\uFEFF\uFEFF", bom: false, expected: "" },
  { prefix: "\uFEFF\uFEFF", bom: true, expected: "\uFEFF" },
])("syncBytes(%j)", (row) => {
  const encoder = new TextEncoder()
  const text = "a\uFEFF\u00e9"
  const input = encoder.encode(row.prefix + text)

  expect(Bom.syncBytes(input, row.bom)).toEqual({
    text,
    bytes: row.expected === undefined ? undefined : encoder.encode(row.expected + text),
  })
  expect(input).toEqual(encoder.encode(row.prefix + text))
})"#;
