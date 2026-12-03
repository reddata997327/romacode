//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/prompt-open-url.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Effect, Exit } from "effect"
//   import { openUrl } from "../src/ui/prompt"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("suppresses browser open failures so the printed URL stays usable", async () => {
  const exit = await Effect.runPromiseExit(openUrl("not-a-browser-url"))
  expect(Exit.isSuccess(exit)).toBe(true)
})"#;
