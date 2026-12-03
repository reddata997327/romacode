//! Rust counterpart of the TypeScript module `romacode/packages/server/test/machine-iroh.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { NodeHttpServer } from "@effect/platform-node"
//   import { isInvalidRequestError, Romacode } from "@romacode/client"
//   import { Database } from "@romacode/core/database/database"
//   import { Environment } from "@romacode/core/environment/index"
//   import { KV } from "@romacode/core/kv"
//   import { MachineTable } from "@romacode/core/machine/sql"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Iroh } from "@romacode/core/machine/iroh"
//   import loadBinding from "@romacode/core/machine/iroh-binding"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Global } from "@romacode/util/global"
//   import { Context, Deferred, Effect, Exit, Layer, Option, Scope, Stream } from "effect"
//   import { HttpRouter, HttpServer, type HttpServerRequest, type HttpServerResponse } from "effect/http"
//   import { randomBytes } from "node:crypto"
//   import { createServer } from "node:http"
//   import { makeWorker } from "../../core/test/fixture/machine-worker"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { createRoutes } from "../src/routes"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The link over Iroh, offline: the home binds on loopback with no relays or address lookup, and a second endpoint of
// the same binding, standing in for the worker, dials the home key at the home's bound address.

const ALPN = Array.from(new TextEncoder().encode("romacode-link/1"))

/** Deterministic read boundaries, without a native stream coalescing or splitting the fixture. */
const reading = (chunks: number[][]) => {
  const unused = () => {
    throw new Error("unexpected stream operation")
  }
  return Iroh.carrier(
    {
      recv: {
        read: async () => chunks.shift() ?? [],
        readExact: unused,
        readToEnd: unused,
        id: unused,
        bytesRead: unused,
        stop: unused,
        receivedReset: unused,
      },
      send: {
        write: unused,
        writeAll: unused,
        finish: unused,
        reset: unused,
        setPriority: unused,
        priority: unused,
        stopped: unused,
        id: unused,
      },
    },
    unused,
  )
}

it.effect("reads many Iroh messages intact and in order from one read", () =>
  Effect.gen(function* () {
    const messages = Array.from({ length: 900 }, (_, index) => {
      const message = new Uint8Array(70).fill(index % 256)
      new DataView(message.buffer).setUint16(0, index)
      return message
    })
    const carrier = reading([messages.flatMap((message) => [0, message.length, ...message])])
    const received = yield* Effect.forEach(messages, () => carrier.receive)
    expect(received).toEqual(messages)
    received[0][0] ^= 1
    expect(received[1]).toEqual(messages[1])
    expect(yield* carrier.receive.pipe(Effect.flip)).toEqual(new Link.Closed())
  }),
)

it.effect("reassembles an Iroh message split across two reads after an earlier message", () =>
  Effect.gen(function* () {
    const carrier = reading([
      [0, 3, 1, 2, 3, 0, 4, 4],
      [5, 6, 7],
    ])
    const first = yield* carrier.receive
    expect(yield* carrier.receive).toEqual(Uint8Array.of(4, 5, 6, 7))
    expect(first).toEqual(Uint8Array.of(1, 2, 3))
    expect(yield* carrier.receive.pipe(Effect.flip)).toEqual(new Link.Closed())
  }),
)

type Endpoint = Effect.Success<ReturnType<typeof Iroh.listen>>

/** The server's routes on a port of their own, counting every import of the Iroh binding. */
const home = Effect.fnUntraced(function* (machines: boolean) {
  const directory = (yield* tmpdirScoped("romacode-machine-iroh-")).path
  const server = createServer()
  const http = yield* NodeHttpServer.make(() => server, { port: 0, host: "127.0.0.1" })
  yield* Effect.addFinalizer(() => Effect.sync(() => server.closeAllConnections()))
  const routes =
    yield* Deferred.make<
      Effect.Effect<HttpServerResponse.HttpServerResponse, unknown, HttpServerRequest.HttpServerRequest | Scope.Scope>
    >()
  yield* http.serve(Effect.flatten(Deferred.await(routes))).pipe(Effect.provide(NodeHttpServer.layerHttpServices))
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
  const state = { loads: 0, endpoint: undefined as Endpoint | undefined }
  const options = {
    password: "secret",
    app: { version: "test-version" },
    database: { path: ":memory:" },
    models: { fetch: false },
    config: { directory, project: false, content: JSON.stringify({ experimental: { machines } }) },
    fs: { filewatcher: false },
  }
  const context = yield* Layer.build(
    createRoutes(options, () => [], overrides).pipe(Layer.provideMerge(NodeHttpServer.layerHttpServices)),
  ).pipe(
    Effect.provideService(Iroh.Testing, {
      offline: true,
      load: () => {
        state.loads++
        return loadBinding()
      },
      watch: (endpoint) => {
        state.endpoint = endpoint
      },
    }),
  )
  yield* Deferred.succeed(routes, Context.get(context, HttpRouter.HttpRouter).asHttpEffect())
  return {
    state,
    context,
    machines: Context.get(context, Machines.Service),
    api: Romacode.make({
      baseUrl: HttpServer.formatAddress(http.address),
      headers: { authorization: `Basic ${btoa("romacode:secret")}` },
    }),
  }
})

/**
 * A worker's endpoint on loopback, its Iroh key from `seed` when given, and a dial of the home key over it whose stream
 * is the link's carrier.
 */
const workerEndpoint = Effect.fnUntraced(function* (home: Endpoint, seed?: Uint8Array) {
  const binding = yield* Effect.promise(() => loadBinding())
  if (!binding) return yield* Effect.die(new Error("no Iroh build for this platform"))
  const builder = binding.Endpoint.builder()
  builder.applyMinimal()
  builder.bindAddr("127.0.0.1:0")
  if (seed) builder.secretKey(Array.from(seed))
  const endpoint = yield* Effect.acquireRelease(
    Effect.promise(() => builder.bind()),
    (endpoint) => Effect.promise(() => endpoint.close()),
  )
  return (key: Uint8Array) =>
    Effect.gen(function* () {
      const address = new binding.EndpointAddr(binding.EndpointId.fromBytes(Array.from(key)), null, home.boundSockets())
      const connection = yield* Effect.acquireRelease(
        Effect.promise(() => endpoint.connect(address, ALPN)),
        (connection) => Effect.sync(() => connection.close(0n, [])),
      )
      const stream = yield* Effect.promise(() => connection.openBi())
      return { connection, carrier: Iroh.carrier(stream, () => connection.close(0n, [])) }
    })
})

const until = Effect.fnUntraced(function* (condition: Effect.Effect<boolean>) {
  const deadline = Date.now() + 10_000
  while (!(yield* condition)) {
    if (Date.now() > deadline) return yield* Effect.die(new Error("timed out"))
    yield* Effect.sleep("10 millis")
  }
})

it.live("pairs a worker over Iroh, carries its frames, and refuses a bad join with 1008", () =>
  Effect.gen(function* () {
    const server = yield* home(true)
    yi"#;
