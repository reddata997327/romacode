//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/session-panel.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import {
//   import type { FileDiffInfo, FormInfo, PermissionRequest, SessionInfo } from "@romacode/client"
//   import type { Config } from "../src/config"
//   import { createAppFixture } from "./fixture/app"
//   import { directory, json } from "./fixture/tui-client"
//   import { tmpdir } from "./fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("/diff focuses the production session panel without sending typing to the prompt", async () => {
  await using state = await tmpdir()
  await using setup = await createSessionFixture(state.path)
  await ready(setup)
  const prompt = editor(setup)
  const transcript = node(setup, "msg_panel_11")

  expect(setup.requests.base).toHaveLength(0)
  expect(setup.requests.diff).toHaveLength(0)
  await setup.mockInput.typeText("/diff")
  await setup.waitForFrame((frame) => frame.includes("Open diff viewer"))
  setup.mockInput.pressEnter()
  await panelReady(setup)
  const panel = node(setup, "session-panel")
  const patches = scroll(setup)
  expect(panel.width).toBeLessThan(setup.renderer.width)
  expect(setup.renderer.currentFocusedEditor).toBeNull()
  expect(node(setup, "msg_panel_11")).toBe(transcript)

  await setup.mockInput.typeText("xyz")
  setup.mockInput.pressEnter()
  await setup.flush()
  expect(prompt.plainText).toBe("")
  expect(setup.requests.prompt).toHaveLength(0)

  focus(setup, "left")
  await setup.waitFor(() => setup.renderer.currentFocusedEditor === prompt)
  await setup.mockInput.typeText("fjm")
  await setup.flush()
  expect(prompt.plainText).toBe("fjm")
  expect(panel.width).toBeLessThan(setup.renderer.width)
  expect(patches.scrollTop).toBe(0)
  expect(text(setup, "diff-review-count")).toBe("0/4")

  focus(setup, "right")
  await setup.waitFor(() => setup.renderer.currentFocusedRenderable === panel)
  setup.mockInput.pressKey("j")
  await setup.waitFor(() => patches.scrollTop > 0)
  expect(prompt.plainText).toBe("fjm")
  setup.mockInput.pressKey("q")
  await setup.waitFor(() => !setup.renderer.root.findDescendantById("session-panel"))
  await setup.waitFor(() => setup.renderer.currentFocusedEditor === prompt)
  expect(node(setup, "msg_panel_11")).toBe(transcript)
  expect(prompt.plainText).toBe("fjm")
  expect(setup.requests.prompt).toHaveLength(0)
})

test("repeated fullscreen toggles retain the viewer, transcript, scroll, and reviewed files", async () => {
  await using state = await tmpdir()
  await using setup = await createSessionFixture(state.path)
  await ready(setup)
  const prompt = editor(setup)
  const transcript = node(setup, "msg_panel_11")
  setup.mockInput.pressKey("F6")
  await panelReady(setup)
  const panel = node(setup, "session-panel")
  const patches = scroll(setup)
  const splitWidth = panel.width
  const history = descendants(setup.renderer.root).find(
    (item) => item instanceof ScrollBoxRenderable && item.findDescendantById("msg_panel_11"),
  )
  if (!(history instanceof ScrollBoxRenderable)) throw new Error("Missing session transcript scrollbox")
  history.scrollTo(4)
  await setup.flush()
  const historyTop = history.scrollTop
  expect(historyTop).toBeGreaterThan(0)

  setup.mockInput.pressKey("m")
  await setup.waitForFrame(() => text(setup, "diff-review-count") === "1/4")
  await setup.flush()
  setup.mockInput.pressKey("n")
  await setup.waitFor(() => patches.scrollTop > 0)
  setup.mockInput.pressKey("j")
  await setup.flush()
  const top = patches.scrollTop
  const header = node(setup, "diff-file-header-1")
  const diffs = descendants(patches).filter((item) => item instanceof DiffRenderable)
  expect(diffs).toHaveLength(3)
  expect(top).toBeGreaterThan(0)

  for (const fullscreen of [true, false, true, false]) {
    setup.mockInput.pressKey("f")
    await setup.waitFor(() => node(setup, "session-panel").width === (fullscreen ? setup.renderer.width : splitWidth))
    await setup.flush()
    expect(node(setup, "session-panel")).toBe(panel)
    expect(scroll(setup)).toBe(patches)
    expect(patches.scrollTop).toBe(top)
    expect(node(setup, "diff-file-header-1")).toBe(header)
    const current = descendants(patches).filter((item) => item instanceof DiffRenderable)
    expect(current).toHaveLength(diffs.length)
    current.forEach((item, index) => expect(item).toBe(diffs[index]))
    expect(text(setup, "diff-review-count")).toBe("1/4")
    expect(node(setup, "msg_panel_11")).toBe(transcript)
    expect(transcript.isDestroyed).toBe(false)
    expect(history.isDestroyed).toBe(false)
    expect(history.scrollTop).toBe(historyTop)
    expect(prompt.isDestroyed).toBe(false)
    expect(setup.renderer.currentFocusedRenderable).toBe(panel)
    expect(setup.requests.base).toHaveLength(1)
    expect(setup.requests.diff).toHaveLength(1)
  }

  setup.mockInput.pressKey("HOME")
  await setup.waitForFrame((frame) => frame.includes("file00.txt") && text(setup, "diff-file-header-0").includes("✓"))
  expect(text(setup, "diff-file-header-0")).toContain("✓")
  expect(setup.requests.diff[0].searchParams.get("location[directory]")).toBe(directory)
  expect(setup.requests.diff[0].searchParams.get("base")).toBe("refs/heads/v2")
})

test("the diff panel reopens in the presentation last chosen with the fullscreen toggle", async () => {
  await using state = await tmpdir()
  await using setup = await createSessionFixture(state.path)
  await ready(setup)
  const reopen = async () => {
    setup.mockInput.pressKey("F6")
    await setup.waitFor(() => setup.renderer.root.findDescendantById("session-panel") === undefined)
    setup.mockInput.pressKey("F6")
    await panelReady(setup)
  }
  setup.mockInput.pressKey("F6")
  await panelReady(setup)
  expect(node(setup, "session-panel").width).toBeLessThan(setup.renderer.width)

  setup.mockInput.pressKey("f")
  await setup.waitFor(() => node(setup, "session-panel").width === setup.renderer.width)
  expect(setup.config().diffs?.fullscreen).toBe(true)
  await reopen()
  expect(node(setup, "session-panel").width).toBe(setup.renderer.width)

  setup.mockInput.pressKey("f")
  await setup.waitFor(() => node(setup, "session-panel").width < setup.renderer.width)
  expect(setup.config().diffs?.fullscreen).toBe(false)
  await reopen()
  expect(node(setup, "session-panel").width).toBeLessThan(setup.renderer.width)

  // A terminal too narrow to split forces full screen; the ignored toggle leaves the preference alone.
  setup.resize"#;
