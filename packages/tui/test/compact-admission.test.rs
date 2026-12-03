//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/compact-admission.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { createTestRenderer } from "@opentui/core/testing"
//   import { InputRenderable } from "@opentui/core"
//   import { Effect, FileSystem } from "effect"
//   import { Global } from "@romacode/util/global"
//   import { createEventStream, createFetch, directory, json } from "./fixture/tui-client"
//   import { tmpdir } from "./fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test.each([70, 120])(
  "/compact renders before model setup, suppresses repeat gestures, and toasts rollback at %i columns",
  async (width) => {
    await using state = await tmpdir()
    const setup = await createTestRenderer({ width, height: 30, kittyKeyboard: true })
    await setup.renderer.setupTerminal()
    setup.renderer.start()
    const ready = Promise.withResolvers<void>()
    const model = Promise.withResolvers<Response>()
    const modelRequested = Promise.withResolvers<void>()
    const events = createEventStream()
    const mutations: string[] = []
    const sessionID = "ses_compact"
    const location = { directory, project: { id: "project", directory, canonical: directory } }
    const calls = createFetch(async (url) => {
      if (url.pathname === `/api/session/${sessionID}`)
        return json({
          data: {
            id: sessionID,
            projectID: "project",
            title: "Compact fixture",
            model: { providerID: "demo", id: "model" },
            location: { directory },
            cost: 0,
            tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
            time: { created: 0, updated: 0 },
          },
        })
      if (url.pathname === `/api/session/${sessionID}/message`) return json({ data: [], cursor: {} })
      if (url.pathname === `/api/session/${sessionID}/inbox` || url.pathname === `/api/session/${sessionID}/permission`)
        return json({ data: [] })
      if (url.pathname === "/api/agent")
        return json({ location, data: [{ id: "build", mode: "primary", hidden: false, permissions: [] }] })
      if (url.pathname === "/api/provider") return json({ location, data: [{ id: "demo", name: "Demo" }] })
      if (url.pathname === "/api/model")
        return json({ location, data: [{ id: "model", providerID: "demo", name: "Demo Model", variants: [] }] })
      if (url.pathname === `/api/session/${sessionID}/model`) {
        mutations.push("model")
        modelRequested.resolve()
        return model.promise
      }
      if (url.pathname === `/api/session/${sessionID}/compact`) {
        mutations.push("compact")
        return json({ data: {} })
      }
      return undefined
    }, events)
    const server = Bun.serve({ port: 0, fetch: (request) => calls.fetch(request) })
    const { run } = await import("../src/app")
    const task = Effect.runPromise(
      run({
        app: { name: "test", version: "test", channel: "test" },
        server: { endpoint: { url: server.url.toString() } },
        config: {
          get: async () => ({
            animations: false,
            experimental: { "new-designs": false },
            theme: { name: "romacode-classic" },
          }),
          update: async () => ({}),
        },
        packages: { prepare: async () => ({ directory: "" }) },
        terminalHandoff: async () => ({ renderer: setup.renderer, mode: "dark", complete: ready.resolve }),
        args: { sessionID },
        log: () => {},
      }).pipe(Effect.provide(Global.layerWith({ state: state.path })), Effect.provide(FileSystem.layerNoop({}))),
    )
    try {
      await ready.promise
      await setup.waitForFrame((frame) => frame.includes("Demo Model"))
      await setup.mockInput.typeText("/compact")
      setup.mockInput.pressEnter()
      const frame = await setup.waitForFrame((frame) => frame.includes("Compaction queued"))
      expect(frame).not.toContain("/compact")
      await setup.mockInput.typeText("/compact")
      setup.mockInput.pressEnter()
      await setup.renderOnce()
      expect(setup.captureCharFrame().match(/Compaction queued/g)).toHaveLength(1)
      await modelRequested.promise
      expect(mutations).toEqual(["model"])

      model.resolve(json({ message: "Model setup failed" }, { status: 400 }))
      const rejected = await setup.waitForFrame((frame) => frame.includes("Model setup failed"))
      expect(rejected).not.toContain("Compaction queued")
      expect(mutations).toEqual(["model"])
    } finally {
      model.resolve(new Response(null, { status: 204 }))
      setup.renderer.destroy()
      await task
      await server.stop()
    }
  },
)

test.each(["first", "second"])(
  "a following prompt commits its selected model after prompt and compaction setup (cached: %s)",
  async (initial) => {
    await using state = await tmpdir()
    const setup = await createTestRenderer({ width: 100, height: 30, kittyKeyboard: true })
    await setup.renderer.setupTerminal()
    setup.renderer.start()
    const ready = Promise.withResolvers<void>()
    const first = Promise.withResolvers<void>()
    const firstRequested = Promise.withResolvers<void>()
    const secondRequested = Promise.withResolvers<string>()
    const events = createEventStream()
    const sessionID = "ses_model_order"
    const location = { directory, project: { id: "project", directory, canonical: directory } }
    const session = {
      id: sessionID,
      projectID: "project",
      title: "Model ordering fixture",
      agent: "build",
      model: { providerID: "demo", id: initial },
      location: { directory },
      cost: 0,
      tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
      time: { created: 0, updated: 0 },
    }
    const mutations: string[] = []
    const calls = createFetch(async (url, request) => {
      if (url.pathname === `/api/session/${sessionID}`) return json({ data: session })
      if (url.pathname === `/api/session/${sessionID}/message`) return json({ data: [], cursor: {} })
      if (url.pathname === `/api/session/${sessionID}/inbox` || url.pathname === `/api/session/${sessionID}/permission`)
        return json({ data: [] })
      if (url.pathname === "/api/agent")
        return json({ location, data: [{ id: "build", mode: "primary", hidden: false, permissions: [] }] })
      if (url.pathname === "/api/provider") return json({ location, data: [{ id: "demo", name: "Demo" }] })
      if (url.pathname === "/api/model")
 "#;
