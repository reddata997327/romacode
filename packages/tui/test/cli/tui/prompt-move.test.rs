//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/prompt-move.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { InputRenderable, TextareaRenderable } from "@romatui/core"
//   import { testRender } from "@romatui/solid"
//   import { usePromptMove } from "../../../src/component/prompt/move"
//   import { ConfigProvider } from "../../../src/config"
//   import { ClientProvider } from "../../../src/context/client"
//   import { DataProvider, useData } from "../../../src/context/data"
//   import { Keymap } from "../../../src/context/keymap"
//   import { LocationProvider, useLocation } from "../../../src/context/location"
//   import { RouteProvider, useRoute } from "../../../src/context/route"
//   import { ThemeProvider } from "../../../src/context/theme"
//   import { DialogProvider } from "../../../src/ui/dialog"
//   import { ToastProvider, useToast } from "../../../src/ui/toast"
//   import { SessionLocationMissing } from "../../../src/routes/session/location-missing"
//   import { emptyThemeSource } from "../../fixture/fixture"
//   import { createApi, createEventStream, createFetch, json } from "../../fixture/tui-client"
//   import { TestTuiContexts } from "../../fixture/tui-environment"
//   import { createTuiResolvedConfig } from "../../fixture/tui-runtime"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @romatui/solid */


















const main = "/tmp/romacode/main"
const clone = "/tmp/romacode/other-clone"
const linked = "/tmp/romacode/linked"
const created = "/tmp/romacode/proj_t/fresh"

test.each([
  { name: "a cached session in another clone", directory: clone, warm: true },
  { name: "an uncached session in a clone subdirectory", directory: `${clone}/packages/tui` },
  { name: "an uncached session in a linked worktree", directory: linked, worktree: linked },
  { name: "a session in a linked worktree subdirectory", directory: `${linked}/packages/tui`, worktree: linked },
  { name: "the home/default location", directory: `${clone}/packages/tui`, home: true },
])("passes the current project and uses server worktree defaults for $name", async (input) => {
  const fixture = await renderMove(input)
  try {
    await fixture.data.project.sync()
    expect(fixture.data.project.get("proj_test")?.canonical).toBe(main)
    if (input.warm) {
      await fixture.data.session.sync("ses_clone")
      await fixture.data.location.syncInfo({ directory: input.directory })
    }
    if (!input.home && !input.warm) {
      expect(fixture.data.session.get("ses_clone")).toBeUndefined()
      expect(fixture.data.location.info({ directory: input.directory })).toBeUndefined()
    }
    if (!input.home) fixture.location.set({ directory: main })

    await fixture.create()

    expect(fixture.requests).toEqual([
      { payload: { projectID: "proj_test", name: "fresh" }, directory: null },
    ])
    expect(fixture.data.location.info({ directory: created })?.project.canonical).toBe(clone)
    expect(fixture.reads.locations.filter((directory) => directory === input.directory)).toHaveLength(
      input.home ? 3 : 1,
    )
    expect(fixture.reads.session).toBe(input.home ? 0 : 1)
    expect(fixture.moves).toEqual([])
    if (!input.home) expect(fixture.route.data).toEqual({ type: "home", location: { directory: created } })
  } finally {
    fixture.app.renderer.destroy()
  }
})

test.each([
  { name: "another clone", launch: main },
  { name: "another project", launch: "/tmp/romacode/elsewhere", launchProjectID: "proj_launch" },
])("uses Home's selected location instead of launch in $name", async (input) => {
  const fixture = await renderMove({ ...input, directory: `${clone}/packages/tui`, home: true })
  try {
    await fixture.data.location.syncInfo()
    const selected = { directory: `${clone}/packages/tui` }
    fixture.location.set(selected)
    expect(fixture.data.location.default().directory).toBe(input.launch)
    expect(fixture.data.location.info(selected)).toBeUndefined()

    const frame = await fixture.create()

    expect(fixture.reads.worktrees).toEqual(["proj_test"])
    expect(frame).toContain(clone)
    expect(frame.indexOf(clone)).toBeLessThan(frame.indexOf(main))
    expect(fixture.requests).toEqual([
      { payload: { projectID: "proj_test", name: "fresh" }, directory: null },
    ])
    expect(fixture.data.location.info(selected)?.project.canonical).toBe(clone)
    expect(fixture.moves).toEqual([])
  } finally {
    fixture.app.renderer.destroy()
  }
})

test.each([false, true])("selecting a workspace opens Home without moving a session (home=%s)", async (home) => {
  const fixture = await renderMove({ directory: clone, home })
  try {
    await fixture.move.open()
    await fixture.app.waitForFrame((frame) => frame.includes("Worktrees") && frame.includes(linked))
    await fixture.app.waitFor(() => fixture.app.renderer.currentFocusedEditor instanceof InputRenderable)
    await fixture.app.mockInput.typeText("linked")
    await fixture.app.waitForFrame((frame) => frame.includes(linked) && !frame.includes(clone))
    fixture.app.mockInput.pressEnter()
    await fixture.app.waitFor(
      () => fixture.route.data.type === "home" && fixture.route.data.location?.directory === linked,
    )
    expect(fixture.route.data).toEqual({ type: "home", location: { directory: linked } })
    expect(fixture.moves).toEqual([])
    expect(fixture.requests).toEqual([])
    expect(fixture.move.pending()).toBe(false)
    if (!home) expect(fixture.data.session.get("ses_clone")?.location.directory).toBe(clone)
  } finally {
    fixture.app.renderer.destroy()
  }
})

test("removal sends project ownership and the destination without a configuration location", async () => {
  const fixture = await renderMove({ directory: clone, home: true })
  try {
    await fixture.move.open()
    await fixture.app.waitForFrame((frame) => frame.includes("Worktrees") && frame.includes(linked))
    await fixture.app.waitFor(() => fixture.app.renderer.currentFocusedEditor instanceof InputRenderable)
    await fixture.app.mockInput.typeText("linked")
    await fixture.app.waitForFrame((frame) => frame.includes(linked) && !frame.includes(clone))
    fixture.app.mockInput.pressKey("d", { ctrl: true })
    await fixture.app.waitForFrame((frame) => frame.includes("again to confirm"))
    fixture.app.mockInput.pressKey("d", { ctrl: true })
    await fixture.app.waitFor(() => fixture.removals.length === 1)
    expect(fixture.removals).toEqual([
      { payload: { projectID: "proj_test", directory: linked, force: false }, directory: null },
    ])
  } finally {
    fixture.app.renderer.destroy()
  }
})

test("refresh explicitly scans the project and preserves the worktree filter", async () => {
  const fixture = await renderMove({ directory: clone, home: true })
  try {
    await fixture.move.open()
    await fixture.app.waitFor(() => fixture.reads.refresh.length === 1)
    await fixture.app.waitForFrame((frame) => frame.includes("Worktrees") && frame.includes(linked))
    await fixture.app.waitFor(() => fixture.app.renderer.currentFocusedEditor instanceof InputRenderable)
    await fixture.app.mockInput.typeText("linked")
    await fixture.app.waitForFrame((frame) => frame.includes(linked) && !frame.includes(clone))
    fixture.app.mockInput.pressKey("r", { ctrl: true })
    await fixture.app.waitFor(() => fix"#;
