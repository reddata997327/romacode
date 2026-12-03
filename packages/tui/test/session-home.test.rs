//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/session-home.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { type Renderable, ScrollBoxRenderable } from "@romatui/core"
//   import { createTestRenderer } from "@romatui/core/testing"
//   import { Effect, FileSystem } from "effect"
//   import { Global } from "@romacode/util/global"
//   import { createEventStream, createFetch, directory, json } from "./fixture/tui-client"
//   import { tmpdir } from "./fixture/fixture"
//   import { waitForHighlightedFrame } from "./fixture/frame"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test.each([
  "bottom",
  "scrolled",
  "cancel",
  "scroll-cancel",
  "up-cancel",
  "mouse-cancel",
  "page-cancel",
  "failure",
  "mixed",
  "close",
  "resize-cancel",
  "settling",
  "settling-scrolled",
  "settling-reveal",
  "prepend",
  "prepend-navigation",
  "prepend-failure",
])("Home loads a stable, bounded beginning (%s)", async (mode) => {
  await using state = await tmpdir()
  const setup = await createTestRenderer({ width: 100, height: 30, kittyKeyboard: true })
  await setup.renderer.setupTerminal()
  setup.renderer.start()
  const session = {
    id: "ses_test",
    title: "Long history",
    projectID: "project",
    location: { directory },
    cost: 0,
    tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
    time: { created: 0, updated: 0 },
  }
  const messages = Array.from({ length: 400 }, (_, index) =>
    mode === "mixed" && index % 2
      ? {
          id: `message-${index}`,
          type: "assistant",
          agent: "build",
          model: { providerID: "demo", id: "demo-model" },
          content: [{ type: "text", text: `History message ${String(index).padStart(4, "0")}` }],
          finish: "stop",
          time: { created: index, completed: index + 1 },
        }
      : {
          id: `message-${index}`,
          type: "user",
          text: `History message ${String(index).padStart(4, "0")}`,
          time: { created: index },
        },
  )
  const pages: { end: number; limit: number }[] = []
  const release = Promise.withResolvers<void>()
  const finish = Promise.withResolvers<void>()
  const prior = Promise.withResolvers<void>()
  const aborted = Promise.withResolvers<void>()
  const events = createEventStream()
  const calls = createFetch(async (url, request) => {
    if (url.pathname === "/api/session") return json({ data: [session], cursor: {} })
    if (url.pathname === "/api/session/ses_test") return json({ data: session })
    if (url.pathname === "/api/session/ses_test/message") {
      const end = Number(url.searchParams.get("cursor") ?? messages.length)
      const limit = Number(url.searchParams.get("limit"))
      const start = Math.max(0, end - limit)
      pages.push({ end, limit })
      if (end < messages.length) {
        request.signal.addEventListener("abort", () => aborted.resolve(), { once: true })
        await (mode.startsWith("prepend") && limit === 20 ? prior.promise : release.promise)
      }
      if (end === 0) await finish.promise
      if (mode === "failure" && end === 0 && pages.filter((page) => page.end === 0).length === 1)
        return json({ message: "offline" }, { status: 503 })
      if (mode === "prepend-failure" && limit === 200) return json({ message: "offline" }, { status: 503 })
      return json({ data: messages.slice(start, end).toReversed(), cursor: end ? { next: String(start) } : {} })
    }
    if (url.pathname === "/api/session/ses_test/inbox") return json({ data: [] })
    if (url.pathname === "/api/session/ses_test/permission") return json({ data: [] })
    return undefined
  }, events)
  const server = Bun.serve({ port: 0, idleTimeout: 0, fetch: (request) => calls.fetch(request) })

  const { run } = await import("../src/app")
  const task = Effect.runPromise(
    run({
      app: { name: "test", version: "test", channel: "test" },
      server: { endpoint: { url: server.url.toString() } },
      config: {
        get: async () => ({
          animations: false,
          tabs: { mode: "off" },
          keybinds: {
            "session.line.up": "f6",
            "session.page.down": "f7",
            "session.page.up": "f8",
            "session.message.previous": "f9",
          },
        }),
        update: async () => ({}),
      },
      packages: { prepare: async () => ({ directory: "" }) },
      terminalHandoff: async () => ({ renderer: setup.renderer, mode: "dark", complete: () => {} }),
      args: { sessionID: "ses_test" },
      log: () => {},
    }).pipe(Effect.provide(Global.layerWith({ state: state.path })), Effect.provide(FileSystem.layerNoop({}))),
  )
  try {
    await waitForHighlightedFrame(setup, (frame) => frame.includes("History message 0399"))
    const findScrollBox = (root: Renderable): ScrollBoxRenderable | undefined =>
      root instanceof ScrollBoxRenderable && root.getRenderable("message-399")
        ? root
        : root.getChildren().map(findScrollBox).find(Boolean)
    const scroll = findScrollBox(setup.renderer.root)
    if (!scroll) throw new Error("session transcript scrollbox was not found")
    const mounted = () => scroll.getChildren().filter((child) => child.id?.startsWith("message-"))
    const maximum = () => Math.max(0, scroll.scrollHeight - scroll.viewport.height)
    if (mode === "scrolled" || mode === "cancel" || mode === "settling-scrolled") {
      setup.mockInput.pressKey("F6")
      await setup.waitForFrame((frame) => frame.includes("Jump to latest"))
    }
    if (mode === "page-cancel" || mode.startsWith("prepend")) {
      scroll.scrollTo(0)
      await setup.waitForFrame((frame) => frame.includes("History message 0380"))
    }
    await setup.waitForVisualIdle()
    const visible = () =>
      JSON.stringify(
        setup
          .captureCharFrame()
          .split("\n")
          .flatMap((line, y) => {
            const message = line.match(/History message (\d{4})/)
            // Markdown fills asynchronously; stable user rows are the viewport anchors.
            if (mode === "mixed" && message && messages[Number(message[1])]?.type === "assistant") return []
            return message ? [{ line: message[0], x: message.index, y }] : []
          }),
      )
    const before = visible()
    const frames = [before]
    const mountCounts: number[] = []
    let navigated = false
    const capture = () => {
      if (visible() !== frames.at(-1)) frames.push(visible())
      if (mode !== "settling-reveal" || scroll.getRenderable("message-0")) mountCounts.push(mounted().length)
      // Otherwise on the"#;
