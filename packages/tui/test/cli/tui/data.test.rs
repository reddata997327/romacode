//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/data.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { testRender } from "@opentui/solid"
//   import type { RomacodeEvent } from "@romacode/client"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { Event } from "@romacode/schema/event"
//   import { Expected } from "../../../../core/test/lib/session-message"
//   import { createEffect, onMount, type ParentProps } from "solid-js"
//   import { ConfigProvider } from "../../../src/config"
//   import { ClientProvider, useClient } from "../../../src/context/client"
//   import { DataProvider as DataProviderBase, useData } from "../../../src/context/data"
//   import { Keymap } from "../../../src/context/keymap"
//   import { LocationProvider, useLocation } from "../../../src/context/location"
//   import { RouteProvider } from "../../../src/context/route"
//   import { TuiAppProvider } from "../../../src/context/runtime"
//   import { StorageProvider } from "../../../src/context/storage"
//   import { ThemeProvider } from "../../../src/context/theme"
//   import { Composer } from "../../../src/routes/session/composer"
//   import { DialogProvider } from "../../../src/ui/dialog"
//   import { ToastProvider } from "../../../src/ui/toast"
//   import { createSessionRows, type SessionRow } from "../../../src/routes/session/rows"
//   import { groupRefs } from "../../../src/routes/session/grouping/session"
//   import { unwrap } from "solid-js/store"
//   import { createApi, createEventStream, createFetch, directory, json, worktree } from "../../fixture/tui-client"
//   import { emptyThemeSource, tmpdir } from "../../fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** @jsxImportSource @opentui/solid */


























const formFields = [{ key: "authorization", type: "external", url: "https://example.com" }] satisfies [
  {
    key: string
    type: "external"
    url: string
  },
]

async function wait(fn: () => boolean, timeout = 2000) {
  const start = Date.now()
  while (!fn()) {
    if (Date.now() - start > timeout) throw new Error("timed out waiting for condition")
    await Bun.sleep(10)
  }
}

function emitEvent(events: ReturnType<typeof createEventStream>, event: RomacodeEvent) {
  events.emit({ ...event, location: { directory } })
}

const config = createTuiResolvedConfig({ session: { verbosity: "medium" } })

function DataProvider(props: ParentProps) {
  return (
    <ConfigProvider config={config}>
      <DataProviderBase directory={process.cwd()}>
        <LocationProvider>
          <SyncLocation />
          {props.children}
        </LocationProvider>
      </DataProviderBase>
    </ConfigProvider>
  )
}

function ProjectProvider(props: ParentProps) {
  return props.children
}

function SyncLocation() {
  const data = useData()
  const location = useLocation()
  createEffect(() => location.set(data.location.default()))
  return null
}

function durable(sessionID: string, seq?: number): { aggregateID: string; seq: number; version: 1 }
function durable<const Version extends number>(
  sessionID: string,
  seq: number,
  version: Version,
): { aggregateID: string; seq: number; version: Version }
function durable(sessionID: string, seq = 0, version = 1) {
  return { aggregateID: sessionID, seq, version }
}

test("does not preload session summaries into the data context", async () => {
  const events = createEventStream()
  let location = false
  let sessions = false
  const calls = createFetch((url) => {
    if (url.pathname === "/api/location") location = true
    if (url.pathname === "/api/session") sessions = true
    return undefined
  }, events)

  const app = await testRender(() => (
    <TestTuiContexts>
      <ClientProvider api={createApi(calls.fetch)}>
        <ProjectProvider>
          <DataProvider>
            <box />
          </DataProvider>
        </ProjectProvider>
      </ClientProvider>
    </TestTuiContexts>
  ))

  try {
    await wait(() => location)
    await Bun.sleep(20)
    expect(sessions).toBe(false)
  } finally {
    app.renderer.destroy()
  }
})

test("syncs VCS info and reloads it on branch updates", async () => {
  const events = createEventStream()
  let branch = "main"
  const calls = createFetch((url) => {
    if (url.pathname !== "/api/vcs") return undefined
    return json({
      location: { directory, project: { id: "proj_test", directory: worktree, canonical: worktree } },
      data: { branch: { current: branch, default: "main" } },
    })
  }, events)
  let data!: ReturnType<typeof useData>

  function Probe() {
    data = useData()
    return <box />
  }

  const app = await testRender(() => (
    <TestTuiContexts>
      <ClientProvider api={createApi(calls.fetch)}>
        <ProjectProvider>
          <DataProvider>
            <Probe />
          </DataProvider>
        </ProjectProvider>
      </ClientProvider>
    </TestTuiContexts>
  ))

  try {
    await wait(() => data.location.vcs.info()?.branch.current === "main")
    branch = "feature"
    emitEvent(events, {
      id: "evt_vcs_branch",
      created: Date.now(),
      type: "vcs.branch.updated",
      data: { branch: "feature" },
    })
    await wait(() => data.location.vcs.info()?.branch.current === "feature")
    expect(data.location.vcs.info()?.branch).toEqual({ current: "feature", default: "main" })
  } finally {
    app.renderer.destroy()
  }
})

test("proactively syncs project metadata most recently active first", async () => {
  const events = createEventStream()
  const calls = createFetch((url) => {
    if (url.pathname !== "/api/project") return
    return json([
      {
        id: "proj_old",
        canonical: "/old/project",
        name: "Old project",
        time: { created: 1, updated: 1, active: 3 },
        sandboxes: [],
      },
      {
        id: "proj_test",
        canonical: worktree,
        name: "Romacode",
        time: { created: 1, updated: 2, active: 2 },
        sandboxes: [],
      },
    ])
  }, events)
  let data!: ReturnType<typeof useData>

  function Probe() {
    data = useData()
    return <box />
  }

  const app = await testRender(() => (
    <TestTuiContexts>
      <ClientProvider api={createApi(calls.fetch)}>
        <ProjectProvider>
          <DataProvider>
            <Probe />
          </DataProvider>
        </ProjectProvider>
      </ClientProvider>
    </TestTuiContexts>
  ))

  try {
    await wait(() => data.project.get("proj_test") !== undefined)
    expect(data.project.list()).toEqual([
      {
        id: "proj_old",
        canonical: "/old/project",
        name: "Old project",
        time: { created: 1, updated: 1, active: 3 },
        sandboxes: [],
      },
      {
        id: "proj_test",
        canonical: worktree,
        name: "Romacode",
        time: { created: 1, updated: 2, active: 2 },
        sandboxes: [],
      },
    ])
  } finally {
    app.renderer.destroy()
  }
})

test("bootstraps MCP data for the TUI location", async () => {
  const events = createEventStream()
  const requests: URL[] = []
  const calls = createFetch((url) => {
    if (url.pathname === "/api/mcp" || url.pathname === "/api/mcp/resource") requests.push(url)
    return undefined
  }, events)

  const app = await testRender(() => (
    <TestTuiContexts>
      <ClientProvider api={createApi(calls.fetch)}>
        <ProjectProvider>
          <DataProvider>
            <box />
          </DataProvider>
        </ProjectProvider>
      </ClientProvider>
    </TestTuiContexts>
  ))

  try {
    await wait(() => requests.length === 2)
    expect(requests.map((url) => url.searchParams.get("location[directory]"))).toEqual([directory, directory])
  } finally {
    app.renderer.destro"#;
