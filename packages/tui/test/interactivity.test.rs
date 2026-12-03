//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/interactivity.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { testRender } from "@romatui/solid"
//   import { expect, test } from "bun:test"
//   import { createSignal } from "solid-js"
//   import { InteractivityProvider, useInteractivity } from "../src/context/interactivity"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */




test("interactivity is independent of the keymap and cannot re-enable a disabled ancestor", async () => {
  const [parent, setParent] = createSignal(true)
  const [child, setChild] = createSignal(true)
  let defaults!: () => boolean
  let enabled!: () => boolean

  function Probe() {
    enabled = useInteractivity()
    return null
  }

  function Harness() {
    defaults = useInteractivity()
    return (
      <InteractivityProvider enabled={parent()}>
        <InteractivityProvider enabled={child()}>
          <Probe />
        </InteractivityProvider>
      </InteractivityProvider>
    )
  }

  const app = await testRender(() => <Harness />)
  try {
    expect(defaults()).toBe(true)
    expect(enabled()).toBe(true)
    setParent(false)
    expect(enabled()).toBe(false)
    setChild(false)
    setChild(true)
    expect(enabled()).toBe(false)
    setParent(true)
    expect(enabled()).toBe(true)
    setChild(false)
    expect(enabled()).toBe(false)
    expect(defaults()).toBe(true)
  } finally {
    app.renderer.destroy()
  }
})"#;
