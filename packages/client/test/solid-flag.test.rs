//! Rust counterpart of the TypeScript module `romacode/packages/client/test/solid-flag.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { createRoot, createSignal } from "solid-js"
//   import { createData, type CreateDataInput } from "../src/solid"
//   import { Romacode, type RomacodeEvent } from "../src/promise"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Listener = Parameters<CreateDataInput["event"]["listen"]>[0]

/** A data store over a fake server whose flag endpoint answers with `flag(directory)`. */
function setup(
  flag: (directory: string) => Response | Promise<Response>,
  resolve: (directory: string) => string = (directory) => directory,
) {
  const listeners = new Set<Listener>()
  const requests: string[] = []
  const api = Romacode.make({
    baseUrl: "http://romacode.local",
    fetch: async (input, init) => {
      const request = input instanceof Request ? input : new Request(input, init)
      const url = new URL(request.url)
      const directory = url.searchParams.get("location[directory]") ?? "/project"
      const location = { directory: resolve(directory) }
      requests.push(`${url.pathname} ${directory}`)
      if (url.pathname === "/api/experimental/flag") return flag(directory)
      if (url.pathname === "/api/location") return Response.json(location)
      if (url.pathname === "/api/project" || url.pathname === "/api/session/active")
        return Response.json(url.pathname === "/api/project" ? [] : {})
      if (url.pathname === "/api/mcp/resource")
        return Response.json({ location, data: { resources: [], templates: [] } })
      if (url.pathname === "/api/vcs") return Response.json({ location, data: {} })
      if (url.pathname === "/api/shell") return Response.json({ location, data: [] })
      return Response.json({ location, data: [] })
    },
  })
  const root = createRoot((dispose) => {
    const [status, setStatus] = createSignal<"connected" | "connecting" | "reconnecting">("connected")
    return {
      data: createData({
        api: () => api,
        directory: "/project",
        connection: { status },
        event: {
          on: () => () => {},
          listen(handler) {
            listeners.add(handler)
            return () => listeners.delete(handler)
          },
        },
      }),
      setStatus,
      dispose,
    }
  })
  const emit = (event: RomacodeEvent) => listeners.forEach((listener) => listener({ name: event.type, details: event }))
  const count = (directory?: string) =>
    requests.filter((request) =>
      directory ? request === `/api/experimental/flag ${directory}` : request.startsWith("/api/experimental/flag "),
    ).length
  return { ...root, emit, count, requests }
}

const until = async (check: () => boolean) => {
  for (let attempt = 0; attempt < 100 && !check(); attempt++) await Bun.sleep(5)
  expect(check()).toBe(true)
}

test("syncs a location's flags with the location and reads them", async () => {
  const state = { enabled: true }
  const app = setup((directory) => Response.json({ location: { directory }, data: { full_codemode: state.enabled } }))
  try {
    expect(app.data.location.flag("full_codemode")).toBe(false)
    await app.data.location.sync({ directory: "/project" })
    expect(app.count()).toBe(1)
    expect(app.data.location.flags.list({ directory: "/project" })).toEqual({ full_codemode: true })
    expect(app.data.location.flag("full_codemode", { directory: "/project" })).toBe(true)
    expect(app.data.location.flag("unknown", { directory: "/project" })).toBe(false)
  } finally {
    app.dispose()
  }
})

test("refreshes flags on config.updated and reconnect", async () => {
  const state = { enabled: false }
  const app = setup((directory) => Response.json({ location: { directory }, data: { full_codemode: state.enabled } }))
  const location = { directory: "/project" }
  try {
    await app.data.location.flags.sync(location)
    expect(app.data.location.flag("full_codemode", location)).toBe(false)

    state.enabled = true
    app.emit({ id: "evt_config", created: 1, type: "config.updated", location, data: {} })
    await until(() => app.data.location.flag("full_codemode", location))

    state.enabled = false
    app.emit({ id: "evt_connected", created: 2, type: "server.connected", data: {} } as RomacodeEvent)
    await until(() => !app.data.location.flag("full_codemode", location))
    expect(app.count()).toBe(3)
  } finally {
    app.dispose()
  }
})

test("location.shutdown invalidates flags without fetching, so an evicted location isn't booted again", async () => {
  const state = { enabled: true }
  const app = setup((directory) => Response.json({ location: { directory }, data: { full_codemode: state.enabled } }))
  const location = { directory: "/project" }
  try {
    await app.data.location.flags.sync(location)
    expect(app.count()).toBe(1)

    state.enabled = false
    app.emit({ id: "evt_shutdown", created: 1, type: "location.shutdown", location, data: {} })
    app.emit({ id: "evt_connected", created: 2, type: "server.connected", data: {} } as RomacodeEvent)
    await Bun.sleep(50)
    expect(app.count()).toBe(1)
    // The last value stays until the location syncs again.
    expect(app.data.location.flag("full_codemode", location)).toBe(true)

    await app.data.location.sync(location)
    expect(app.count()).toBe(2)
    expect(app.data.location.flag("full_codemode", location)).toBe(false)
  } finally {
    app.dispose()
  }
})

test("config.updated from a location that shut down refreshes its flags again", async () => {
  const state = { enabled: true }
  const app = setup((directory) => Response.json({ location: { directory }, data: { full_codemode: state.enabled } }))
  const location = { directory: "/project" }
  try {
    await app.data.location.flags.sync(location)
    state.enabled = false
    app.emit({ id: "evt_shutdown", created: 1, type: "location.shutdown", location, data: {} })
    app.emit({ id: "evt_connected", created: 2, type: "server.connected", data: {} } as RomacodeEvent)
    await Bun.sleep(50)
    expect(app.count()).toBe(1)

    app.emit({ id: "evt_config", created: 3, type: "config.updated", location, data: {} })
    await until(() => !app.data.location.flag("full_codemode", location))
    expect(app.count()).toBe(2)
  } finally {
    app.dispose()
  }
})

test("an older server without the en"#;
