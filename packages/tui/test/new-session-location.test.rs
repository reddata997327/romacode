//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/new-session-location.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { newSessionLocation } from "../src/config/new-session-location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("uses the launch directory by default", () => {
  expect(newSessionLocation("launch", "/launch", { directory: "/session", workspaceID: "work-1" })).toEqual({
    directory: "/launch",
  })
})

test("inherits the active session location when configured", () => {
  expect(newSessionLocation("inherit", "/launch", { directory: "/session", workspaceID: "work-1" })).toEqual({
    directory: "/session",
    workspaceID: "work-1",
  })
})

test("falls back to the launch directory without an active session", () => {
  expect(newSessionLocation("inherit", "/launch")).toEqual({ directory: "/launch" })
})

test("does not inherit an unavailable active location", () => {
  expect(
    newSessionLocation(
      "inherit",
      "/launch",
      { directory: "/deleted", workspaceID: "work-1" },
      { directory: "/deleted", workspaceID: "work-1" },
    ),
  ).toEqual({ directory: "/launch" })
})"#;
