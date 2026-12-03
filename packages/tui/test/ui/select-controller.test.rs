//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/ui/select-controller.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("reconciles and moves selections with explicit boundary policy", () => {
  expect([reconcileSelection(3, 0), reconcileSelection(4, 3), reconcileSelection(2, 6)]).toEqual([0, 2, 2])
  expect([
    moveSelection(0, { count: 3, delta: -1, policy: "clamp" }),
    moveSelection(2, { count: 3, delta: 1, policy: "clamp" }),
    moveSelection(0, { count: 3, delta: -1, policy: "wrap" }),
    moveSelection(2, { count: 3, delta: 1, policy: "wrap" }),
  ]).toEqual([0, 2, 2, 0])
})

test("reveals selections within bounded windows", () => {
  expect([
    revealSelectionOffset(5, { count: 20, limit: 8, selected: 3 }),
    revealSelectionOffset(3, { count: 20, limit: 8, selected: 11 }),
    revealSelectionOffset(3, { count: 20, limit: 8, selected: 10 }),
    revealSelectionOffset(20, { count: 20, limit: 8, selected: 19 }),
  ]).toEqual([3, 4, 3, 12])
})

test("keeps the selection inside a manually scrolled window", () => {
  expect([
    reconcileSelectionWindow(5, { count: 40, limit: 10, offset: 17 }),
    reconcileSelectionWindow(25, { count: 40, limit: 10, offset: 10 }),
    reconcileSelectionWindow(12, { count: 40, limit: 10, offset: 10 }),
  ]).toEqual([17, 19, 12])
})

test("keeps movement offsets and preview margins in bounds", () => {
  expect([
    moveSelectionOffset(0, { count: 20, limit: 8, selected: 6, direction: 1 }),
    moveSelectionOffset(8, { count: 20, limit: 8, selected: 9, direction: -1 }),
    moveSelectionOffset(12, { count: 20, limit: 8, selected: 19, direction: 1 }),
    moveSelectionOffset(4, { count: 4, limit: 8, selected: 3, direction: 1 }),
  ]).toEqual([1, 7, 12, 0])
})"#;
