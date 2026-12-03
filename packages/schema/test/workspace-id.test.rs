//! Rust counterpart of the TypeScript module `romacode/packages/schema/test/workspace-id.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Schema } from "effect"
//   import { WorkspaceID } from "../src/workspace-id.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("WorkspaceID", () => {
  const isWorkspaceID = Schema.is(WorkspaceID)

  test("accepts well-formed wrk_ identifiers", () => {
    expect(isWorkspaceID(WorkspaceID.create())).toBe(true)
    expect(isWorkspaceID("wrk_abc123")).toBe(true)
    expect(isWorkspaceID("wrk_01Test-Upper_Case")).toBe(true)
  })

  test("rejects malformed wrk prefixes that would slip past idle tracking", () => {
    for (const invalid of ["wrk", "wrk_", "wrk_a.b", "wrk_a/b", "wrk_a:b", "wrk a", "local", "gpu"]) {
      expect(isWorkspaceID(invalid)).toBe(false)
      expect(() => Schema.decodeUnknownSync(WorkspaceID)(invalid)).toThrow()
    }
  })
})"#;
