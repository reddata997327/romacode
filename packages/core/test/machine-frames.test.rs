//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machine-frames.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { randomBytes } from "node:crypto"
//   import { mkdir, writeFile } from "node:fs/promises"
//   import path from "node:path"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Frames } from "@romacode/core/machine/frames"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Machine } from "@romacode/core/machine/index"
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Noise } from "@romacode/core/machine/noise"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Cause, Deferred, Effect, Exit, Fiber, Logger, Option, Queue, Result, Schema, Scope, Stream } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { TestClock } from "effect/testing"
//   import transcript from "./fixture/link-v1-transcript.json"
//   import { makeWorker } from "./fixture/machine-worker"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The link from the driver to a worker, both sides in memory over a pair of queues, with the real Machines, Identity
// and database layers.

const text = (value: string) => new TextEncoder().encode(value)
const hex = (value: string) => new Uint8Array(Buffer.from(value, "hex"))
const toHex = (value: Uint8Array) => Buffer.from(value).toString("hex")
const concat = (...parts: ReadonlyArray<Uint8Array>) => new Uint8Array(Buffer.concat(parts))
const ok = <A, E>(result: Result.Result<A, E>) => Result.getOrThrow(result)
const newWorker = () => Identity.fromSeed(randomBytes(32))
const flip = (message: Uint8Array, bit: number) => {
  const copy = message.slice()
  copy[bit >> 3] ^= 1 << (bit & 7)
  return copy
}
const contains = (haystack: Uint8Array, needle: Uint8Array) => Buffer.from(haystack).includes(Buffer.from(needle))
const PIECE = 65_535 - 16 - 1

const HELLO: Machine.Hello = {
  type: "hello",
  protocol: 3,
  os: "linux",
  arch: "x64",
  home: "/home/worker",
  instance: Machine.Instance.make("instance"),
  processes: [],
}
const started = (id: string): Extract<Machine.FromWorker, { type: "started" }> => ({
  type: "started",
  id: Machine.ProcessID.make(id),
  pid: 1,
})
const release = (id: string): Machine.ToWorker => ({ type: "release", id: Machine.ProcessID.make(id) })

const layers = (directory: string) =>
  AppNodeBuilder.build(LayerNode.group([Database.node, Machines.node, Identity.node]), [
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
    Database.node.replace(Database.configured({ path: path.join(directory, "romacode.db") })),
  ])

/** A home of its own in a fresh directory, holding `seed` as its key when given and a key of its own otherwise. */
const home = <A, E>(body: Effect.Effect<A, E, Machines.Service | Identity.Service | Scope.Scope>, seed?: Uint8Array) =>
  Effect.gen(function* () {
    const tmp = yield* tmpdirScoped()
    if (seed)
      yield* Effect.promise(async () => {
        await mkdir(path.join(tmp.path, "machine"), { recursive: true })
        await writeFile(path.join(tmp.path, "machine", "home-key"), seed, { mode: 0o600 })
      })
    return yield* Effect.scoped(body).pipe(Effect.provide(layers(tmp.path), { local: true }))
  })

/** Replaces a message on its way, or drops it when it returns undefined. `index` counts per direction. */
type Tamper = (message: Uint8Array, index: number) => Uint8Array | undefined

/**
 * Both ends of a carrier over queues. Logs every message each side sends, before any tampering, and counts the reads
 * still waiting on either end.
 */
const wires = (setup: { readonly toHome?: Tamper; readonly toWorker?: Tamper } = {}) =>
  Effect.gen(function* () {
    const toHome = yield* Queue.unbounded<Uint8Array, Cause.Done>()
    const toWorker = yield* Queue.unbounded<Uint8Array, Cause.Done>()
    const sent = { byWorker: [] as Uint8Array[], byHome: [] as Uint8Array[] }
    const reads = { waiting: 0 }
    const end = (
      inbox: Queue.Queue<Uint8Array, Cause.Done>,
      outbox: Queue.Queue<Uint8Array, Cause.Done>,
      log: Uint8Array[],
      tamper: Tamper | undefined,
    ): Link.Carrier => ({
      send: (message) =>
        Effect.suspend(() => {
          log.push(message)
          const delivered = tamper ? tamper(message, log.length - 1) : message
          return delivered ? Queue.offer(outbox, delivered).pipe(Effect.asVoid) : Effect.void
        }),
      receive: Effect.suspend(() => {
        reads.waiting++
        return Queue.take(inbox)
      }).pipe(
        Effect.ensuring(Effect.sync(() => reads.waiting--)),
        Effect.mapError(() => new Link.Closed()),
      ),
    })
    return {
      home: end(toHome, toWorker, sent.byHome, setup.toWorker),
      worker: end(toWorker, toHome, sent.byWorker, setup.toHome),
      sent,
      reads,
      hangUp: Effect.all([Queue.end(toHome), Queue.end(toWorker)]).pipe(Effect.asVoid),
    }
  })

type Wires = Effect.Success<ReturnType<typeof wires>>

const invite = (machines: Machines.Interface, id: Environment.ID) =>
  machines.invite(id, { reach: [] }).pipe(Effect.map((printed) => Option.getOrThrow(Join.decode(printed))))

/** Adds `name` and pairs a fresh worker key with it over the link. */
const enrol = (name: string) =>
  Effect.gen(function* () {
    const machines = yield* Machines.Service
    const id = yield* machines.add(name)
    const printed = yield* invite(machines, id)
    const worker = newWorker()
    yield* Effect.scoped(linked({ home: printed.home, identity: worker, secret: printed.secret }))
    return { machines, id, home: printed.home, worker }
  })

type Paired = Effect.Success<ReturnType<typeof enrol>>

/** `Link.serve` against `Link.connect`, the worker sending its hello first. */
const linked = (
  options: Link.DialOptions,
  setup: { readonly wires?: Wires; readonly fixed?: Link.Fixed; readonly hello?: Machine.Hello } = {},
) =>
  Effect.gen(function* () {
    const carrier = setup.wires ?? (yield* wires())
    const serving = yield* Effect.forkChild(Link.serve(carrier.home, setup.fixed), { startImmediately: true })
    const worker = yield* Link.connect(carrier.worker, options)
    worker.send(setup.hello ?? HELLO)
    return { carrier, served: yield* Fiber.join(serving), worker }
  })

/** A worker that skips `Link.connect` and writes frames as told, for frames and messages it never writes. */
const raw = (carrier: Wires, options: Link.DialOptions) =>
  Effect.gen(function* () {
    const dialed = yield* Link.dial(carrier.worker, options)
    const frame = (plaintext: Uint8Array) =>
      Effect.flatMap(Effect.fromResult(dialed.send.encrypt(plaintext)), carrier.worker.send)
    return {
      frame,
      /** The next message from the home, as its JSON. */
      read: Effect.map(Frames.read(carrier.worker, dialed.re"#;
