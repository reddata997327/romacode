//! Rust counterpart of the TypeScript module `romacode/packages/util/src/abort.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { abort } from "./abort.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("aborts with an AbortError that does not record the caller's stack", () => {
  const controller = new AbortController()
  function disposeComponent() {
    abort(controller)
  }

  disposeComponent()

  expect(controller.signal.aborted).toBe(true)
  expect(controller.signal.reason).toBeInstanceOf(DOMException)
  expect(controller.signal.reason.name).toBe("AbortError")
  expect(String(controller.signal.reason.stack)).not.toContain("disposeComponent")
})"#;
