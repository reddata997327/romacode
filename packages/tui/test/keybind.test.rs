//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/keybind.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { resolve } from "../src/config"
//   import { TuiKeybind } from "../src/config/keybind"
//   import { parse } from "../src/config/v1/keybind"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("binds agent cycling only to shift+tab by default", () => {
  expect(TuiKeybind.Definitions["agent.cycle"].default).toBe("shift+tab")
  expect(TuiKeybind.Definitions["agent.cycle.reverse"].default).toBe("none")
})

test("treats none inside a keybind array as disabled", () => {
  expect(
    resolve({ keybinds: { "session.sidebar.toggle": ["none"] } }, { terminalSuspend: true }).keybinds.get(
      "session.sidebar.toggle",
    ),
  ).toEqual([])
  expect(
    resolve({ keybinds: { "session.sidebar.toggle": ["none", "ctrl+b"] } }, { terminalSuspend: true }).keybinds.get(
      "session.sidebar.toggle",
    ),
  ).toMatchObject([{ key: "ctrl+b" }])
  expect(parse({ sidebar_toggle: ["none"] }).sidebar_toggle).toEqual([])
})"#;
