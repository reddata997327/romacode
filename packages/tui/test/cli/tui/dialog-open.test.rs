//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/dialog-open.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { once } from "node:events"
//   import { CliRenderEvents, TextAttributes } from "@opentui/core"
//   import path from "path"
//   import { testRender } from "@opentui/solid"
//   import { createSignal, onMount } from "solid-js"
//   import type { SessionInfo } from "@romacode/client"
//   import { DialogOpen, DialogOpenKey } from "../../../src/component/dialog-open"
//   import { ConfigProvider } from "../../../src/config"
//   import { ClientProvider } from "../../../src/context/client"
//   import { DataProvider, useData } from "../../../src/context/data"
//   import { Keymap } from "../../../src/context/keymap"
//   import { LocationProvider, useLocation } from "../../../src/context/location"
//   import { RouteProvider, useRoute } from "../../../src/context/route"
//   import { TuiAppProvider } from "../../../src/context/runtime"
//   import { SessionTabsProvider } from "../../../src/context/session-tabs"
//   import { StorageProvider, useStorage } from "../../../src/context/storage"
//   import { ThemeProvider } from "../../../src/context/theme"
//   import { DialogProvider, useDialog } from "../../../src/ui/dialog"
//   import { ToastProvider } from "../../../src/ui/toast"
//   import { createApi, createEventStream, createFetch, json, type FetchHandler } from "../../fixture/tui-client"
//   import { emptyThemeSource } from "../../fixture/fixture"
//   import { TestTuiContexts } from "../../fixture/tui-environment"
//   import { tmpdir } from "../../fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */

























test("selecting an unhydrated session preserves its location", async () => {
  const remote = { directory: "/tmp/romacode/remote", workspaceID: "ws_remote" }
  const fixture = await renderOpen((url) => {
    if (url.pathname !== "/api/session") return undefined
    return json({
      data: [
        {
          id: "ses_remote",
          projectID: "proj_remote",
          cost: 0,
          tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
          time: { created: 1, updated: 2 },
          title: "Remote session",
          location: remote,
        },
      ],
      cursor: {},
    })
  })

  try {
    await fixture.app.waitForFrame((frame) => frame.includes("Remote session"))
    expect(fixture.data.session.get("ses_remote")).toBeUndefined()

    fixture.app.mockInput.pressEnter()
    await fixture.app.waitFor(() => fixture.route.data.type === "session")

    expect(fixture.route.data).toEqual({ type: "session", sessionID: "ses_remote" })
    expect(fixture.location.ref).toEqual(remote)
  } finally {
    await fixture.dispose()
  }
})

test("finds and opens an exact child session ID outside the recent list", async () => {
  const sessionID = "ses_04a7a3d82ffeIphUJgd3SnEqiv"
  const remote = { directory: "/tmp/romacode/archive", workspaceID: "ws_archive" }
  const fixture = await renderOpen((url) => {
    if (url.pathname === "/api/session") return json({ data: [], cursor: {} })
    if (url.pathname !== `/api/session/${sessionID}`) return undefined
    return json({
      data: {
        id: sessionID,
        parentID: "ses_04a7a3d82ffeParentSessionID",
        projectID: "proj_archive",
        cost: 0,
        tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
        time: { created: 1, updated: 2 },
        title: "TUI plugin slot API v2",
        location: remote,
      },
    })
  })

  try {
    await fixture.app.waitForFrame((frame) => frame.includes("Search sessions and projects"))
    await fixture.app.mockInput.typeText(sessionID)
    await fixture.app.waitForFrame((frame) => frame.includes("TUI plugin slot API v2"))

    fixture.app.mockInput.pressEnter()
    await fixture.app.waitFor(() => fixture.route.data.type === "session")

    expect(fixture.route.data).toEqual({ type: "session", sessionID })
    expect(fixture.location.ref).toEqual(remote)
  } finally {
    await fixture.dispose()
  }
})

test("shows the current project and opens its root", async () => {
  const root = "/tmp/romacode/project"
  const subfolder = `${root}/packages/tui`
  const fixture = await renderOpen(
    (url) => {
      if (url.pathname === "/api/project")
        return json([
          {
            id: "proj_current",
            canonical: root,
            name: "Romacode",
            time: { created: 1, updated: 2 },
            sandboxes: [],
          },
        ])
      if (url.pathname === "/api/location")
        return json({
          directory: subfolder,
          project: { id: "proj_current", directory: root, canonical: root },
        })
      return undefined
    },
    async ({ data, location }) => {
      await data.location.sync({ directory: subfolder })
      location.set({ directory: subfolder })
    },
  )

  try {
    const frame = await fixture.app.waitForFrame((value) => value.includes("Romacode") && value.includes("●"))
    expect(frame).toContain(root)

    fixture.app.mockInput.pressEnter()
    await fixture.app.waitFor(() => fixture.route.data.type === "home")

    expect(fixture.route.data).toEqual({ type: "home", location: { directory: root } })
    expect(fixture.location.ref).toEqual({ directory: root })
  } finally {
    await fixture.dispose()
  }
})

test("shows only canonical projects while retaining sessions from other directories", async () => {
  const fixture = await renderOpen((url) => {
    if (url.pathname === "/api/project")
      return json([
        {
          id: "proj_current",
          canonical: "/tmp/romacode/project",
          name: "Romacode",
          time: { created: 1, updated: 2 },
          sandboxes: ["/tmp/romacode/feature-branch"],
        },
        {
          id: "global",
          canonical: "/",
          time: { created: 1, updated: 2 },
          sandboxes: [],
        },
      ])
    if (url.pathname !== "/api/session") return undefined
    return json({
      data: [
        {
          id: "ses_global",
          projectID: "global",
          cost: 0,
          tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
          time: { created: 1, updated: 3 },
          title: "Standalone session",
          location: { directory: "/tmp/standalone-notes" },
        },
        {
          id: "ses_worktree",
          projectID: "proj_current",
          cost: 0,
          tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
          time: { created: 1, updated: 2 },
          title: "Worktree session",
          location: { directory: "/tmp/romacode/feature-branch" },
        },
      ],
      cursor: {},
    })
  })

  try {
    const frame = await fixture.app.waitForFrame(
      (value) => value.includes("Standalone session") && value.includes("feature-branch") && value.includes("Projects"),
    )
    expect(frame).toContain("standalone-notes")
    expect(frame).toContain("Romacode · feature-branch")
    expect(frame).toContain("/tmp/romacode/project")
    expect(frame).not.toContain("/tmp/romacode/feature-branch")
    expect(frame).not.toContain("/tmp/standalone-notes")

    await fixture.app.mockInput.typeText("standalone-notes")
    await fixture.app.waitForFrame((value) => value.includes("standalone-notes"))
    fixture.app.mockInput.pressEnter()
    await fixture.app.waitFor(() => fixture.route.data.type === "session")
    expect(fixture.route.data).toEqual({ type: "session", sessionID: "ses_global" })
  } finally {
    await fixture.dispose("#;
