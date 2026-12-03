//! Rust counterpart of the TypeScript module `romacode/packages/server/test/client-mcp.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { NodeHttpServer } from "@effect/platform-node"
//   import { Location } from "@romacode/core/location"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { LocationLifecycle } from "@romacode/core/location-lifecycle"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Mcp } from "@romacode/core/mcp/index"
//   import { Session } from "@romacode/core/session"
//   import { Tool } from "@romacode/core/tool"
//   import { McpTool } from "@romacode/core/tool/mcp"
//   import { Context, Effect, Exit, Layer, Schedule, Scope } from "effect"
//   import { HttpRouter, HttpServer } from "effect/http"
//   import { createServer } from "node:http"
//   import path from "node:path"
//   import { connectClientMcp } from "../../client/src/mcp"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerProcess } from "../src/process"
//   import { createRoutes } from "../src/routes"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The DOM lib hides Bun's WebSocket constructor overload that accepts upgrade request headers.
declare const WebSocket: {
  new (url: string | URL, options?: Bun.WebSocketOptions): globalThis.WebSocket
}

const authorization = `Basic ${btoa("romacode:secret")}`

const serve = Effect.fnUntraced(function* () {
  const directory = (yield* tmpdirScoped("romacode-client-mcp-")).path
  const context = yield* Layer.build(
    createRoutes({
      password: "secret",
      app: { version: "test-version" },
      database: { path: ":memory:" },
      models: { fetch: false },
      config: { directory, project: false, content: "{}" },
      fs: { filewatcher: false },
    }).pipe(Layer.provideMerge(NodeHttpServer.layerHttpServices)),
  )
  const server = createServer()
  const http = yield* NodeHttpServer.make(() => server, { port: 0, host: "127.0.0.1" })
  yield* Effect.addFinalizer(() => Effect.sync(() => server.closeAllConnections()))
  yield* http
    .serve(Context.get(context, HttpRouter.HttpRouter).asHttpEffect())
    .pipe(Effect.provide(NodeHttpServer.layerHttpServices))
  const base = HttpServer.formatAddress(http.address)
  const location = LocationServiceMap.Service.get(
    LocationServiceMap.canonical(Location.Ref.make({ directory: directory as Location.Ref["directory"] })),
  )
  return {
    base,
    directory,
    context,
    url: (query: Record<string, string>) => {
      const url = new URL("/api/experimental/client-mcp", base)
      url.protocol = "ws:"
      url.searchParams.set("location[directory]", directory)
      for (const [key, value] of Object.entries(query)) url.searchParams.set(key, value)
      return url
    },
    inLocation: <A, E>(effect: Effect.Effect<A, E, Mcp.Service | Tool.Service | McpTool.Service>) =>
      effect.pipe(Effect.provide(location), Effect.provideContext(context)),
  }
})

/** Hosts an MCP server over a WebSocket opened to the endpoint, recording each call's session. */
const connectClient = (url: URL, headers?: Record<string, string>) =>
  Effect.acquireRelease(
    Effect.promise(async () => {
      const socket = new WebSocket(url, { headers })
      const state = { open: false, initialized: false, closed: false, code: 0 }
      const sessions: unknown[] = []
      const reply = (id: unknown, result: unknown) => socket.send(JSON.stringify({ jsonrpc: "2.0", id, result }))
      socket.addEventListener("open", () => {
        state.open = true
      })
      socket.addEventListener("message", (event) => {
        const message = JSON.parse(String(event.data))
        if (message.method === "initialize")
          return reply(message.id, {
            protocolVersion: message.params.protocolVersion,
            capabilities: { tools: {} },
            serverInfo: { name: "test-client", version: "1.0.0" },
          })
        if (message.method === "notifications/initialized") {
          state.initialized = true
          return
        }
        if (message.method === "tools/list")
          return reply(message.id, {
            tools: [{ name: "open_terminal", description: "Open a terminal", inputSchema: { type: "object" } }],
          })
        if (message.method === "tools/call") {
          sessions.push(message.params._meta?.["ai.romacode/sessionID"])
          return reply(message.id, { content: [{ type: "text", text: "opened" }] })
        }
        if (message.id !== undefined && message.method) reply(message.id, {})
      })
      socket.addEventListener("close", (event) => {
        state.closed = true
        state.code = event.code
      })
      return { socket, state, sessions }
    }),
    (client) => Effect.sync(() => client.socket.close()),
  )

const until = (check: () => boolean | Promise<boolean>) =>
  Effect.promise(async () => check()).pipe(
    Effect.flatMap((done) => (done ? Effect.void : Effect.fail("pending"))),
    Effect.retry({ times: 500, schedule: Schedule.spaced("10 millis") }),
    Effect.orDie,
  )

const registryIDs = Effect.gen(function* () {
  const registration = yield* McpTool.Service
  yield* registration.flush
  const registry = yield* Tool.Service
  return (yield* registry.list()).map((tool) => tool.id)
})

it.live(
  "attaches a client MCP server for the lifetime of its socket",
  () =>
    Effect.gen(function* () {
      const server = yield* serve()
      const client = yield* connectClient(server.url({ name: "tui" }), { authorization })
      const tools = () => Effect.runPromise(server.inLocation(Mcp.Service.use((mcp) => mcp.tools())))

      yield* until(async () => (await tools()).length > 0)
      expect((yield* Effect.promise(tools)).map((tool) => [tool.server, tool.name])).toEqual([["tui", "open_terminal"]])
      yield* until(() =>
        Effect.runPromise(server.inLocation(registryIDs)).then((ids) => ids.includes("tui_open_terminal")),
      )

      const call = (sessionID: string) =>
        Effect.runPromise(
          server.inLocation(
            Mcp.Service.use((mcp) =>
              mcp.callTool({ server: "tui", name: "open_terminal", sessionID: Session.ID.make(sessionID) }),
            ),
          ),
        )
      const result = yield* Effect.promise(() => call("ses_client_mcp"))
      expect(result.content).toEqual([{ type: "text", text: "opened" }])
      expect(client.sessions).toEqual(["ses_client_mcp"])

      client.socket.close()
      yield* until(async () => (await tools()).length === 0)
      yield* until(() =>
        Effect.runPromise(server.inLocation(registryIDs)).then((ids) => !ids.includes("tui_open_terminal")),
      )
    }),
  20_000,
)

it.live(
  "closes a client MCP socket with 1012 on reload and reattaches to the fresh location",
  () =>
    Effect.gen(function* () {
      const server = yield* serve()
      const events: string[] = []
      class RecordingWebSocket extends globalThis.WebSocket {
        constructor(...args: ConstructorParameters<typeof globalThis.WebSocket>) {
          super(...args)
          this.addEventListener("close", ("#;
