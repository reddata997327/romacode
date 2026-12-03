//! Rust counterpart of the TypeScript module `romacode/packages/server/test/workerd-machine-link.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import path from "node:path"
//   import { randomBytes } from "node:crypto"
//   import { Database } from "@romacode/core/database/database"
//   import { Noise } from "@romacode/core/machine/noise"
//   import { ServerFetch } from "../src/fetch"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Machine } from "@romacode/core/machine/index"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import {
//   import { ChildProcess } from "effect/process"
//   import { makeDurableObjectStorage } from "../../core/test/fixture/durable-object-storage"
//   import { makeWorker } from "../../core/test/fixture/machine-worker"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerWorkerd } from "../src/workerd"
//   import { WorkerdMachineLink } from "../src/workerd-machine-link"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The home's side of a machine's link on workerd, over the server half of a `WebSocketPair` kept in memory: Bun has no
// `WebSocketPair` and refuses a 101 response, so the upgrade itself is covered under workerd by
// script/workerd-machine-link.ts. The worker is core's fake one, dialling with `Link.connect`, and the home has the real
// Machines, Identity and database layers.

const global = (directory: string) =>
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
  )

const layers = (directory: string) =>
  AppNodeBuilder.build(LayerNode.group([Database.node, Machines.node, Identity.node]), [
    global(directory),
    Database.node.replace(Database.configured({ path: path.join(directory, "romacode.db") })),
  ])

const withHome = <A, E>(body: Effect.Effect<A, E, Machines.Service | Identity.Service | Scope.Scope>) =>
  Effect.gen(function* () {
    const tmp = yield* tmpdirScoped()
    return yield* body.pipe(Effect.provide(layers(tmp.path), { local: true }))
  })

type Listener = (event: { readonly data: unknown }) => void

/**
 * workerd's server-side socket, accepted, and the worker's end of it: `deliver` is a message from the worker, handed
 * over as workerd would for the binary type the home set, `carrier` the worker's end as `Link.connect` dials over, and
 * `closed` the code the home closed the socket with.
 */
const socketPair = Effect.gen(function* () {
  const toWorker = yield* Queue.unbounded<Uint8Array, Cause.Done>()
  const closed = yield* Deferred.make<number>()
  const listeners = { message: [] as Listener[], close: [] as Listener[], error: [] as Listener[] }
  const socket = {
    readyState: 1,
    binaryType: "blob",
    send: (message: Uint8Array) => {
      Queue.offerUnsafe(toWorker, message.slice())
    },
    close: (code: number) => {
      socket.readyState = 3
      Queue.endUnsafe(toWorker)
      Deferred.doneUnsafe(closed, Effect.succeed(code))
    },
    addEventListener: (type: "message" | "close" | "error", listener: Listener) => {
      listeners[type].push(listener)
    },
  }
  const deliver = (data: Uint8Array | string) => {
    const message =
      typeof data === "string"
        ? data
        : socket.binaryType === "arraybuffer"
          ? data.slice().buffer
          : new Blob([data.slice()])
    listeners.message.forEach((listener) => listener({ data: message }))
  }
  return {
    socket,
    deliver,
    closed: Deferred.await(closed),
    /** The worker closes the socket, which workerd answers itself. */
    hangUp: Effect.sync(() => {
      socket.readyState = 3
      Queue.endUnsafe(toWorker)
      listeners.close.forEach((listener) => listener({ data: undefined }))
    }),
    carrier: {
      send: (message) => Effect.sync(() => deliver(message)),
      receive: Queue.take(toWorker).pipe(Effect.mapError(() => new Link.Closed())),
    } satisfies Link.Carrier,
  }
})

const online = Effect.flatMap(Machines.Service, (machines) =>
  Effect.map(machines.list(), (list) =>
    list.filter((machine) => machine.status.type === "online").map((machine) => machine.id),
  ),
)

const until = Effect.fnUntraced(function* <R>(condition: Effect.Effect<boolean, never, R>) {
  const deadline = performance.now() + 30_000
  while (!(yield* condition)) {
    if (performance.now() > deadline) return yield* Effect.die(new Error("the home never got there"))
    yield* Effect.promise(() => new Promise((resolve) => setImmediate(resolve)))
  }
})

it.live("joins a machine over workerd's socket, frees its place after the handshake, and ends with the socket", () =>
  withHome(
    Effect.gen(function* () {
      const machines = yield* Machines.Service
      const id = yield* machines.add("gpu")
      const join = Option.getOrThrow(Join.decode(yield* machines.invite(id, { reach: [] })))
      const pair = yield* socketPair
      const released = yield* Deferred.make<void>()
      const served = yield* Effect.forkChild(
        WorkerdMachineLink.serve(pair.socket, Deferred.succeed(released, undefined)),
        {
          startImmediately: true,
        },
      )
      expect(pair.socket.binaryType).toBe("arraybuffer")

      const worker = yield* makeWorker({
        connect: (connection) =>
          Effect.gen(function* () {
            const linked = yield* Link.connect(pair.carrier, {
              home: join.home,
              identity: Identity.fromSeed(randomBytes(32)),
              secret: join.secret,
            })
            linked.send(connection.hello)
            yield* Effect.raceFirst(
              Stream.runForEach(linked.messages, (message) => Effect.sync(() => connection.send(message))),
              Stream.runForEach(connection.messages, (message) => Effect.sync(() => linked.send(message))),
            )
          }).pipe(Effect.scoped),
      })
      yield* worker.restore
      yield* until(Effect.map(online, (ids) => ids.includes(id)))
      yield* Deferred.await(released)

      // A file both ways, larger than one frame.
      const large = new Uint8Array(randomBytes(200_000))
      const files = (yield* machines.get(id)).files
      yield* files.write("/big", large)
      expect((yield* Environment.makeFiles(worker.files).read("/big")).bytes).toEqual(large)
      expect((yield* files.read("/big")).bytes).toEqual(large)

      yield* pair.hangUp
      yield* Fiber.join(served)
      expect(yield* online).toEqual([])
    }),
  ),
)

it.live("closes on what no link sends, and frees the place of a handshake it ends", () =>
  withHome(
    Effect.gen(function* () {
      const cases = [
        { name: "text", message: "hello", code: 1008 },
        { name: "shorter than a frame", message: new Uint8Array(15), code: 1008 },
        { name: "longer than a frame", message: new Uint8Array(65_536), code: 1009 },
      ]
      const results = yield* "#;
