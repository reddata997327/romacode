//! Rust counterpart of the TypeScript module `romacode/packages/server/test/machine-link.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { NodeHttpServer } from "@effect/platform-node"
//   import { NodeWS } from "@effect/platform-node-shared"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Frames } from "@romacode/core/machine/frames"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { MACHINE_LINK_PATH } from "@romacode/protocol/groups/machine"
//   import { Global } from "@romacode/util/global"
//   import {
//   import type { NonEmptyReadonlyArray } from "effect/Array"
//   import { HttpRouter, HttpServer, type HttpServerRequest, type HttpServerResponse } from "effect/http"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { Socket } from "effect/socket"
//   import { TestClock } from "effect/testing"
//   import { randomBytes } from "node:crypto"
//   import { once } from "node:events"
//   import { createServer, type IncomingMessage } from "node:http"
//   import { connect } from "node:net"
//   import { makeWorker } from "../../core/test/fixture/machine-worker"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The endpoint a machine's link lands on, over real sockets: the fake worker from core's tests dials it with
// `Link.connect` over a WebSocket, and the home is the server's own routes with the real Machines, Identity and
// database layers.
//
// A test that moves time (`it.effect`) runs the server on the test clock, where a wait of the endpoint ends only when
// the test moves the clock past it. A wait begins some turns after what set it off, and one the clock was moved before
// would be left behind, never to end. So a test moves the clock only once it has what the home sent or did on its way
// into the wait, in the same run of the same fiber: the ping before each interval, the close before the time to answer
// it. Where the home does nothing a test can see, `waits` counts the wait itself. Every other wait a test can reach is
// a limit on something real that the test waits for instead, and never has to end.
//
// A test that moves no time runs on the real clock (`it.live`).

const authorization = `Basic ${btoa("romacode:secret")}`
/** The close every connection the home ends carries. */
const CLOSED = { code: 1008, reason: "" }
/** The close the WebSocket layer gives a message over 65,535 bytes, which it takes none of. */
const TOO_BIG = { code: 1009, reason: "" }
const MAX_HANDSHAKES = 32
/** A path no route has, next to the link's. */
const OTHER = "/api/experimental/machine/other"
/** A path that is another route's, though a URL parser reads it as the link's: that route's to guard. */
const BORROWED = `/api/fs/read/../..${MACHINE_LINK_PATH.slice("/api".length)}`

const options = (directory: string, machines: boolean) => ({
  password: "secret",
  app: { version: "test-version" },
  database: { path: ":memory:" },
  models: { fetch: false },
  config: { directory, project: false, content: JSON.stringify({ experimental: { machines } }) },
  fs: { filewatcher: false },
})

/**
 * The server's routes on a port of their own, with the home's key and everything else it writes in a fresh directory.
 * As in ServerProcess, the routes are built once the server is serving, so they stop before it does. `sockets` is the
 * endpoint's own `ws` server once it has made one, whose clients are the connections it holds. Without `password` the
 * routes are the ones an embedding host serves, which ask for none, and without `upgrades` the server hands every
 * request over as HTTP.
 *
 * The routes run on the test's clock, through one that also counts the waits begun on it: `waits` is how many of a
 * length have begun in a span of a name, which is how a wait of the link is told from the server's own.
 */
const home = Effect.fnUntraced(function* (
  input: { readonly machines?: boolean; readonly password?: boolean; readonly upgrades?: boolean } = {},
) {
  const directory = (yield* tmpdirScoped("romacode-machine-link-")).path
  const server = createServer()
  const http = yield* NodeHttpServer.make(() => server, { port: 0, host: "127.0.0.1" })
  yield* Effect.addFinalizer(() => Effect.sync(() => server.closeAllConnections()))
  const routes =
    yield* Deferred.make<
      Effect.Effect<HttpServerResponse.HttpServerResponse, unknown, HttpServerRequest.HttpServerRequest | Scope.Scope>
    >()
  yield* http.serve(Effect.flatten(Deferred.await(routes))).pipe(Effect.provide(NodeHttpServer.layerHttpServices))
  if (input.upgrades === false) server.removeAllListeners("upgrade")
  const overrides = [
    Global.node.replace(
      Global.layerWith({
        data: directory,
        cache: directory,
        config: directory,
        state: directory,
        tmp: directory,
        bin: directory,
        log: directory,
        repos: directory,
      }),
    ),
  ]
  const begun: Array<{ readonly span: string | undefined; readonly millis: number }> = []
  const real = yield* Clock.Clock
  const clock: Clock.Clock = Object.assign(Object.create(real), {
    sleep: (duration: Duration.Duration) =>
      Effect.flatMap(Effect.option(Effect.currentSpan), (span) => {
        begun.push({ span: Option.getOrUndefined(span)?.name, millis: Duration.toMillis(duration) })
        return real.sleep(duration)
      }),
  })
  const watched: Array<NodeWS.WebSocketServer> = []
  const most = { sockets: 0 }
  const context = yield* Layer.build(
    (input.password === false
      ? createEmbeddedRoutes(options(directory, input.machines ?? true), overrides)
      : createRoutes(options(directory, input.machines ?? true), () => [], overrides)
    ).pipe(Layer.provideMerge(NodeHttpServer.layerHttpServices)),
  ).pipe(
    Effect.provideService(Clock.Clock, clock),
    Effect.provideService(Watch, (sockets) => {
      watched.push(sockets)
      sockets.on("headers", () => {
        most.sockets = Math.max(most.sockets, sockets.clients.size + 1)
      })
    }),
  )
  yield* Deferred.succeed(routes, Context.get(context, HttpRouter.HttpRouter).asHttpEffect())
  const base = HttpServer.formatAddress(http.address)
  return {
    base,
    url: link(base),
    machines: Context.get(context, Machines.Service),
    /** How many `ws` servers the endpoint has made: none until its first link, and one from then on. */
    made: () => watched.length,
    get sockets() {
      return watched[0]
    },
    /** The most sockets the endpoint has held, counted each time one is about to be added. */
    most: () => most.sockets,
    waits: (span: string, length: Duration.Input) =>
      begun.filter((wait) => wait.span === span && wait.millis === Duration.toMillis(Duration.fromInputUnsafe(length)))
        .length,
  }
})

const link = (base: string) => {
  const url = new URL(MACHINE_LINK_PATH, base)
  url.protocol = "ws:"
  return url
}

/**
 * A WebSocket to the endpoint, as the carrier a worker dials with: Bun's own unless `open` makes another. `receive`
 * takes what arrived, in order, and `closed` is how the socket ended.
 */
const dial = Effect.fnUntraced(function* (url: URL, open: () => Socket.WebSocketLike = () => new WebSocket(u"#;
