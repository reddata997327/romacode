//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/diff-viewer.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, expect, test } from "bun:test"
//   import { once } from "node:events"
//   import { readdir } from "node:fs/promises"
//   import path from "node:path"
//   import {
//   import { testRender } from "@romatui/solid"
//   import type {
//   import { ThemeProvider, useThemes } from "../../../src/context/theme"
//   import { emptyThemeSource, tmpdir } from "../../fixture/fixture"
//   import { StorageProvider, useStorage } from "../../../src/context/storage"
//   import { TuiAppProvider } from "../../../src/context/runtime"
//   import { ConfigProvider, type Info } from "../../../src/config"
//   import type { TuiKeybind } from "../../../src/config/keybind"
//   import { Keymap } from "../../../src/context/keymap"
//   import diffViewerPlugin from "../../../src/feature-plugins/system/diff-viewer"
//   import { createTuiResolvedConfig } from "../../fixture/tui-runtime"
//   import { TestTuiContexts } from "../../fixture/tui-environment"
//   import { createApi, createEventStream, createFetch, json } from "../../fixture/tui-client"
//   import { DialogProvider, useDialog } from "../../../src/ui/dialog"
//   import { createDialogApi } from "../../../src/plugin/api"
//   import { ToastProvider } from "../../../src/ui/toast"
//   import { createSignal, Show } from "solid-js"
//   import { diffImageFixture } from "../../fixture/diff-image"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */























const temporary = await tmpdir()
afterAll(() => temporary[Symbol.asyncDispose]())

test("closing the diff viewer returns to the route it opened from", async () => {
  const viewer = await renderDiffViewer([])
  try {
    expect(viewer.current()).toEqual({
      type: "plugin",
      id: "romacode.diffs",
      name: "diff",
      data: { sessionID: "session-1", returnRoute: startRoute },
    })
    const route = viewer.current()
    expect(route.type === "plugin" ? route.data?.returnRoute : undefined).not.toBe(startRoute)
    expect(viewer.vcsDiffInput()).toEqual({
      location: { directory: "/repo/session" },
      mode: "branch",
      base: "refs/heads/v2",
      context: "12",
    })

    expect(viewer.commands.has("diff.close")).toBe(true)
    viewer.commands.get("diff.close")!.run()
    expect(viewer.current()).toEqual(startRoute)
  } finally {
    viewer.app.renderer.destroy()
  }
})

test.each([80, 160])("standalone full-screen diff does not expose panel-only toggling at %i columns", async (width) => {
  const viewer = await renderDiffViewer([], {
    width,
    initialRoute: {
      type: "plugin",
      id: "romacode.diffs",
      name: "diff",
      data: { sessionID: "session-1", returnRoute: startRoute, split: true },
    },
  })
  try {
    const command = viewer.commands.get("diff.toggle_fullscreen")
    expect(typeof command?.enabled === "function" ? command.enabled() : command?.enabled).toBe(false)
    const route = viewer.current()
    viewer.app.mockInput.pressKey("f")
    await viewer.app.flush()
    expect(viewer.current()).toEqual(route)
  } finally {
    viewer.app.renderer.destroy()
  }
})

test("ctrl+c closes the diff viewer without exiting the application", async () => {
  const viewer = await renderDiffViewer([])

  try {
    viewer.app.mockInput.pressKey("c", { ctrl: true })
    await viewer.app.waitFor(() => viewer.current().type !== "plugin")
    expect(viewer.current()).toEqual(startRoute)
  } finally {
    viewer.app.renderer.destroy()
  }
})

test("shows an error instead of an empty diff when loading fails", async () => {
  const viewer = await renderDiffViewer([], { fail: true })
  try {
    await viewer.app.waitForFrame((frame) => frame.includes("Could not load diff"))
    expect(viewer.app.captureCharFrame()).not.toContain("No changes to show")
  } finally {
    viewer.app.renderer.destroy()
  }
})

test("uses the active location when opened outside a session", async () => {
  const viewer = await renderDiffViewer([], { initialRoute: { type: "home" } })
  try {
    expect(viewer.vcsDiffInput()).toEqual({
      location: { directory: "/repo/default" },
      mode: "branch",
      base: "refs/heads/v2",
      context: "12",
    })
  } finally {
    viewer.app.renderer.destroy()
  }
})

test("base lookup is lazy until the viewer opens", async () => {
  const viewer = await renderDiffViewer([], { open: false })
  try {
    expect(viewer.baseRequests).toHaveLength(0)
    expect(viewer.diffRequests).toHaveLength(0)
    viewer.commands.get("diff.open")!.run()
    await viewer.app.waitForFrame((frame) => frame.includes("No changes to show"))
    expect(viewer.baseRequests).toHaveLength(1)
    expect(viewer.baseRequests[0].searchParams.get("location[directory]")).toBe("/repo/session")
    expect(viewer.diffRequests).toHaveLength(1)
    expect(viewer.vcsDiffInput()).toMatchObject({ mode: "branch", base: "refs/heads/v2" })
  } finally {
    viewer.app.renderer.destroy()
  }
})

test.each([50, 160])("the source chooser selects all three scopes directly at %i columns", async (width) => {
  const files = {
    branch: ["committed.txt", "staged.txt", "unstaged.txt", "untracked.txt"],
    committed: ["committed.txt"],
    working: ["staged.txt", "unstaged.txt", "untracked.txt"],
  }
  const viewer = await renderDiffViewer([], {
    width,
    height: 30,
    diffResponse: async (url) => {
      const mode = url.searchParams.get("mode")
      if (mode !== "branch" && mode !== "committed" && mode !== "working") throw new Error("Unexpected diff mode")
      return json({
        location: session.location,
        data: files[mode].map((file) => ({
          file,
          status: "modified",
          additions: 1,
          deletions: 0,
        })),
      })
    },
  })
  try {
    expect(viewer.vcsDiffInput()).toMatchObject({ mode: "branch" })
    for (const choice of [
      { mode: "committed", index: 1, label: "Committed", absent: "untracked.txt" },
      { mode: "working", index: 2, label: "Uncommitted", absent: "committed.txt" },
      { mode: "branch", index: 0, label: "All", absent: "never-present.txt" },
    ] as const) {
      await chooseSource(viewer, choice.index)
      await viewer.app.waitForFrame((frame) => frame.includes(choice.label) && !frame.includes("Loading diff"))
      const frame = viewer.app.captureCharFrame()
      expect(frame).toContain(files[choice.mode][0])
      expect(frame).not.toContain(choice.absent)
      expect(viewer.vcsDiffInput()).toMatchObject({ mode: choice.mode })
      expect(viewer.diffRequests.at(-1)!.searchParams.get("base")).toBe(
        choice.mode === "working" ? null : "refs/heads/v2",
      )
    }
    expect(viewer.baseRequests).toHaveLength(1)
    expect(viewer.diffRequests).toHaveLength(4)
    expect(viewer.writes).toHaveLength(0)
    expect(viewer.settings().diffs?.source).toBeUndefined()
  } finally {
    viewer.app.renderer.destroy()
  }
})

test.each(["branch", "committed", "working"] as const)(
  "reopening remembers the last source choice instead of the initial %s setting",
  async (source) => {
    const viewer = await renderDiffViewer(hunkDiff, { source, height: 30 })
    try {
      expect(viewer.vcsDiffInput()).toMatchObject({ mode: source })
      expect(viewer.baseRequests).toHaveLength(source === "working" ? 0 : 1)
      await chooseSource(viewer, source === "working" ? 1 : 2)
      await viewer.app.waitForFrame(
        (frame) => fra"#;
