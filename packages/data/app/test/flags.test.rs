//! Rust counterpart of the TypeScript module `romacode/packages/data/app/test/flags.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterEach, describe, expect, test } from "bun:test"
//   import { enabledDataFlags } from "../src/lib/flags"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const saved = { flags: process.env.DATA_FLAGS, stage: process.env.STAGE }

afterEach(() => {
  if (saved.flags === undefined) delete process.env.DATA_FLAGS
  else process.env.DATA_FLAGS = saved.flags
  if (saved.stage === undefined) delete process.env.STAGE
  else process.env.STAGE = saved.stage
})

describe("data flags", () => {
  test("DATA_FLAGS ignores names that aren't flags", () => {
    delete process.env.STAGE
    process.env.DATA_FLAGS = "unknown,-other"
    expect(enabledDataFlags()).toEqual([])
  })
})"#;
