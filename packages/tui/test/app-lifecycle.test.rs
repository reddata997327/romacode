//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/app-lifecycle.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, spyOn, test } from "bun:test"
//   import { EmbeddedTerminalRenderable, type Renderable } from "@romatui/core"
//   import { createTestRenderer } from "@romatui/core/testing"
//   import { Effect, FileSystem } from "effect"
//   import { Global } from "@romacode/util/global"
//   import * as Open from "@romacode/util/open"
//   import { waitForGoUpsellConnect } from "../src/component/dialog-go-upsell"
//   import { GoUpsellArtRenderable } from "../src/component/go-upsell-art"
//   import { SimulationRenderer } from "@romacode/simulation/frontend/renderer"
//   import path from "node:path"
//   import { Writable } from "node:stream"
//   import { createEventStream, createFetch, directory, json } from "./fixture/tui-client"
//   import { tmpdir } from "./fixture/fixture"
//   import { createAppFixture } from "./fixture/app"
//   import { waitForHighlightedFrame } from "./fixture/frame"
//   import type { PluginInfo } from "@romacode/client"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test.each([100, 44])("Ctrl-O is immediate, dismissible, and prunes cached deletions at width %s", async (width) => {
  await using state = await tmpdir()
  const requested = Promise.withResolvers<void>()
  const response = Promise.withResolvers<Response>()
  const projects = Promise.withResolvers<Response>()
  const refresh = Promise.withResolvers<Response>()
  const cachedSession = {
    id: "ses_cached",
    title: "Cached session",
    projectID: "proj_fixture",
    location: { directory: "/fixture" },
    cost: 0,
    tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
    time: { created: 1, updated: 2 },
  }
  let requests = 0
  await using setup = await createAppFixture({
    width,
    state: state.path,
    fetch: (url) => {
      if (url.pathname === "/api/session") {
        requests++
        requested.resolve()
        if (requests === 1) return response.promise
        if (requests === 2 || requests === 4) return refresh.promise.then((response) => response.clone())
        if (requests > 4) return new Response("Unavailable", { status: 503 })
        return json({ data: [cachedSession], cursor: {} })
      }
      if (url.pathname === "/api/project") return projects.promise
      return undefined
    },
  })
  try {
    await setup.ready
    await setup.waitForFrame((frame) => frame.includes("commands"))
    setup.mockInput.pressKey("o", { ctrl: true })
    await requested.promise
    await setup.renderOnce()
    expect(setup.captureCharFrame()).toContain("Search sessions")
    expect(setup.captureCharFrame()).toContain("Refreshing")
    projects.resolve(
      json([
        {
          id: "proj_fixture",
          canonical: "/fixture",
          name: "Fixture project",
          time: { created: 1, updated: 2 },
          sandboxes: [],
        },
      ]),
    )
    await setup.waitForFrame((frame) => frame.includes("Fixture project"))
    setup.mockInput.pressKey("o", { ctrl: true })
    expect(requests).toBe(1)
    setup.mockInput.pressEscape()
    await setup.waitForFrame((frame) => !frame.includes("Fixture project"))
    response.resolve(json({ data: [{ ...cachedSession, id: "ses_disposed", title: "Disposed response" }], cursor: {} }))
    await setup.renderOnce()
    expect(setup.captureCharFrame()).not.toContain("Fixture project")
    setup.mockInput.pressKey("o", { ctrl: true })
    await setup.waitForFrame((frame) => frame.includes("Refreshing"))
    expect(setup.captureCharFrame()).not.toContain("Disposed")
    setup.mockInput.pressEscape()
    await setup.waitForFrame((frame) => !frame.includes("Fixture project"))
    setup.mockInput.pressKey("o", { ctrl: true })
    await setup.waitForFrame((frame) => frame.includes("Cached"))
    setup.mockInput.pressEscape()
    await setup.waitForFrame((frame) => !frame.includes("Fixture project"))
    setup.mockInput.pressKey("o", { ctrl: true })
    await setup.waitForFrame((frame) => frame.includes("Cached") && frame.includes("Refreshing"))
    setup.events.emit({
      id: "evt_deleted",
      created: 1,
      type: "session.deleted",
      durable: { aggregateID: "ses_cached", seq: 1, version: 2 },
      data: { sessionID: "ses_cached" },
    })
    await setup.waitForFrame((frame) => !frame.includes("Cached"))
    refresh.resolve(json({ data: [cachedSession], cursor: {} }))
    await setup.waitForFrame((frame) => frame.includes("Fixture project") && !frame.includes("Refreshing"))
    expect(setup.captureCharFrame()).not.toContain("Cached")
    setup.mockInput.pressEscape()
    await setup.waitForFrame((frame) => !frame.includes("Fixture project"))
    setup.mockInput.pressKey("o", { ctrl: true })
    await setup.waitForFrame((frame) => frame.includes("Could not refresh sessions"))
    expect(setup.captureCharFrame()).not.toContain("Cached")
  } finally {
    response.resolve(json({ data: [], cursor: {} }))
    projects.resolve(json([]))
    refresh.resolve(json({ data: [], cursor: {} }))
  }
})

test.each(["dismissed", "refreshing"])(
  "Ctrl-O retains committed movement of a cached-only session while %s",
  async (phase) => {
    await using state = await tmpdir()
    const refresh = Promise.withResolvers<Response>()
    const metadata = Promise.withResolvers<Response>()
    const destinationRequested = Promise.withResolvers<void>()
    const cached = {
      id: "ses_cached_move",
      title: "Cached movement",
      projectID: "proj_old",
      location: { directory: "/fixture/old" },
      cost: 0,
      tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
      time: { created: 1, updated: 2 },
    }
    let requests = 0
    const locations: string[] = []
    await using setup = await createAppFixture({
      state: state.path,
      config: { animations: false, tabs: { mode: "off" } },
      fetch: (url) => {
        if (url.pathname === "/api/session") {
          if (url.searchParams.has("parentID")) {
            const parent = url.searchParams.get("parentID")
            if (parent && parent !== "null") return json({ data: [], cursor: {} })
          }
          return requests++ === 0
            ? json({ data: [cached], cursor: {} })
            : refresh.promise.then((response) => response.clone())
        }
        if (url.pathname === `/api/session/${cached.id}`) return metadata.promise
        if (url.pathname === `/api/session/${cached.id}/message`) return json({ data: [], cursor: {} })
        if (
          url.pathname === `/api/session/${cached.id}/inbox` ||
          url.pathname === `/api/session/${cached.id}/permission`
        )
          return json({ data: [] })
        if (url.pathname === "/api/project")
          return json(
            ["old", "new"].map((name) => ({
              id: `proj_${name}`,
              canonical: `/fixture/${name}`,
              name: name === "old" ? "Old" : "New",
              time: { created: 1, updated: 2 },
              sandboxes: [],
            })),
          )
        if (url.pathname === "/api/"#;
