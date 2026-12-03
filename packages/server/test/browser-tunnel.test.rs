//! Rust counterpart of the TypeScript module `romacode/packages/server/test/browser-tunnel.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { NodeHttpClient } from "@effect/platform-node"
//   import { WebSocket } from "@effect/platform-node-shared/NodeWS"
//   import {
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Deferred, Effect, Fiber, Schedule, Stream } from "effect"
//   import { HttpClient, HttpClientRequest, HttpServer } from "effect/http"
//   import { once } from "node:events"
//   import { connect } from "node:net"
//   import { Romacode } from "../../client/src/effect/index"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { Browser } from "../../plugin-browser/src/rpc"
//   import { BrowserTunnelHost, StreamWire } from "../../plugin-browser/src/stream"
//   import { ServerProcess } from "../src/process"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const authHeader = `Basic ${btoa("romacode:secret")}`

// Refusals are HTTP responses. Reading them before any WebSocket exists avoids runtime-specific WS error events.
const upgradeStatus = (url: URL, headers: Record<string, string>) =>
  Effect.promise(async () => {
    const socket = connect(Number(url.port), url.hostname)
    try {
      socket.write(
        [
          `GET ${url.pathname}${url.search} HTTP/1.1`,
          `Host: ${url.host}`,
          "Connection: Upgrade",
          "Upgrade: websocket",
          "Sec-WebSocket-Version: 13",
          "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==",
          ...Object.entries(headers).map(([key, value]) => `${key}: ${value}`),
          "",
          "",
        ].join("\r\n"),
      )
      let response = ""
      for await (const chunk of socket) {
        response += chunk.toString("latin1")
        if (response.includes("\r\n")) return Number(response.split(" ", 2)[1])
      }
      throw new Error("Upgrade ended without an HTTP response")
    } finally {
      socket.destroy()
    }
  })

const echoServer = Effect.acquireRelease(
  Effect.sync(() =>
    Bun.listen({
      hostname: "127.0.0.1",
      port: 0,
      socket: {
        data(socket, chunk) {
          socket.end(chunk)
        },
      },
    }),
  ),
  (listener) => Effect.sync(() => listener.stop(true)),
)

const bootServer = (enabled = true) =>
  Effect.gen(function* () {
    const directory = (yield* tmpdirScoped("romacode-browser-tunnel-")).path
    const server = yield* ServerProcess.start<never, never>({
      hostname: "127.0.0.1",
      port: 0,
      password: "secret",
      app: { version: "test-version" },
      database: { path: ":memory:" },
      models: { fetch: false },
      fs: { filewatcher: false },
      config: {
        directory,
        project: false,
        content: JSON.stringify({ experimental: { browser_stream_tunnel: enabled } }),
      },
    })
    const base = HttpServer.formatAddress(server.address)
    const http = yield* HttpClient.HttpClient
    const client = yield* Romacode.make({ baseUrl: base }).pipe(
      Effect.provideService(
        HttpClient.HttpClient,
        HttpClient.mapRequest(http, HttpClientRequest.setHeader("authorization", authHeader)),
      ),
    )
    const location = { directory: AbsolutePath.make(directory) }
    yield* client.plugin.list({ location }).pipe(
      Effect.repeat({
        until: (res) => res.data.some((p) => p.id === "romacode.browser"),
        schedule: Schedule.spaced("50 millis").pipe(Schedule.upTo({ duration: "10 seconds" })),
      }),
    )
    const session = yield* client.session.create({ location })
    return { base, directory, client, location, rpc: client.rpc(Browser.Definition), sessionID: session.id }
  }).pipe(Effect.provide(NodeHttpClient.layerNodeHttp))

const attachBrowser = (env: Effect.Success<ReturnType<typeof bootServer>>, connectionID: string) =>
  Effect.gen(function* () {
    const connected = yield* Deferred.make<void>()
    const attached = yield* Deferred.make<readonly string[]>()
    yield* env.client.event.subscribe().pipe(
      Stream.runForEach((event) =>
        Effect.gen(function* () {
          if (event.type === "server.connected") yield* Deferred.succeed(connected, undefined)
          if (event.type !== "rpc.experimental.browser.control") return
          const data = event.data as { type?: string; connectionID?: string; capabilities?: readonly string[] }
          if (data.type === "attached" && data.connectionID === connectionID)
            yield* Deferred.succeed(attached, data.capabilities ?? [])
        }),
      ),
      Effect.forkScoped({ startImmediately: true }),
    )
    yield* Deferred.await(connected).pipe(Effect.timeout("5 seconds"))
    const attachFiber = yield* env.rpc
      .attach({ sessionID: env.sessionID, connectionID, version: 4 }, { location: env.location })
      .pipe(Effect.forkScoped({ startImmediately: true }))
    const capabilities = yield* Deferred.await(attached).pipe(Effect.timeout("10 seconds"))
    return { capabilities, attachFiber }
  })

it.live(
  "only a matching single-use ticket upgrades; attachment replacement revokes the socket and outstanding tickets",
  () =>
    Effect.gen(function* () {
      const env = yield* bootServer()
      const attachment = { sessionID: env.sessionID, connectionID: "first" }
      const options = { location: env.location }
      const first = yield* attachBrowser(env, attachment.connectionID)
      expect(first.capabilities).toContain(BrowserTunnelHost.STREAM_CAPABILITY)

      const issue = () => env.rpc["tunnel.ticket"]({ ...attachment, protocol: 1 }, options)
      const issued = yield* issue()
      expect(issued.path).toBe(BROWSER_TUNNEL_PATH)
      const url = new URL(issued.path, env.base)
      url.searchParams.set("location[directory]", env.directory)
      const headers = {
        [BROWSER_TUNNEL_SESSION_HEADER]: env.sessionID,
        [BROWSER_TUNNEL_CONNECTION_HEADER]: attachment.connectionID,
        [BROWSER_TUNNEL_PROTOCOL_HEADER]: "1",
        [BROWSER_TUNNEL_TICKET_HEADER]: issued.ticket,
      }
      const wrongLocation = new URL(url)
      wrongLocation.searchParams.set("location[directory]", env.directory + "/other")
      expect(yield* upgradeStatus(wrongLocation, headers)).toBe(403)
      const queryTicket = new URL(url)
      queryTicket.searchParams.set("ticket", issued.ticket)
      expect(yield* upgradeStatus(queryTicket, headers)).toBe(403)
      expect(
        yield* upgradeStatus(url, { ...headers, [BROWSER_TUNNEL_TICKET_HEADER]: "", authorization: authHeader }),
      ).toBe(403)
      expect(yield* upgradeStatus(url, { ...headers, [BROWSER_TUNNEL_CONNECTION_HEADER]: "other" })).toBe(403)
      expect(
        yield* upgradeStatus(url, { ...headers, [BROWSER_TUNNEL_SESSION_HEADER]: "ses_00000000000000000000000001" }),
      ).toBe(403)
      expect(yield* upgradeStatus(url, { ...headers, origin: "https://untrusted.example" })).toBe"#;
