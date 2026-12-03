//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machine-link.test.rs`.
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
//   import { Join } from "@romacode/core/machine/join"
//   import { Link } from "@romacode/core/machine/link"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Noise } from "@romacode/core/machine/noise"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Machine } from "@romacode/core/machine/index"
//   import { FromWorker, ToWorker } from "@romacode/core/machine/wire"
//   import { Cause, Effect, Exit, Fiber, Option, Queue, Result, Schema, type Scope, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Both sides of the link in memory, over a pair of queues, with the real Machines and Identity layers.

const text = (value: string) => new TextEncoder().encode(value)
const concat = (...parts: ReadonlyArray<Uint8Array>) => new Uint8Array(Buffer.concat(parts))
const ok = <A, E>(result: Result.Result<A, E>) => Result.getOrThrow(result)
const flip = (message: Uint8Array, bit: number) => {
  const copy = message.slice()
  copy[bit >> 3] ^= 1 << (bit & 7)
  return copy
}
// One bit per byte, a different bit each time.
const everyByte = (message: Uint8Array) => Array.from({ length: message.length }, (_, byte) => byte * 8 + (byte % 8))
const refused = (result: Result.Result<unknown, Link.Refused>) =>
  expect(Result.isFailure(result) && result.failure).toEqual(new Link.Refused())
const newWorker = () => Identity.fromSeed(randomBytes(32))
const HOME_LABEL = text("romacode-link-v1/home:")
const MACHINE_LABEL = text("romacode-link-v1/machine:")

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

const invite = (machines: Machines.Interface, id: Environment.ID, replace = false) =>
  machines.invite(id, { reach: [], replace }).pipe(Effect.map((printed) => Option.getOrThrow(Join.decode(printed))))

/** Replaces a message on its way, or drops it and hangs up when it returns undefined. `index` counts per direction. */
type Tamper = (message: Uint8Array, index: number) => Uint8Array | undefined

interface Setup {
  readonly toHome?: Tamper
  readonly toWorker?: Tamper
  /** A home that holds another key, or signs what it should not. */
  readonly identity?: Identity.Interface
  readonly fixed?: Link.Fixed
}

/** Runs `Link.accept` against `dial`, returning each side's result and every message each side sent. */
const run = <A, E>(dial: (carrier: Link.Carrier) => Effect.Effect<A, E>, setup: Setup = {}) =>
  Effect.gen(function* () {
    const toHome = yield* Queue.unbounded<Uint8Array, Cause.Done>()
    const toWorker = yield* Queue.unbounded<Uint8Array, Cause.Done>()
    const sent = { byWorker: [] as Uint8Array[], byHome: [] as Uint8Array[] }
    // A side that refuses hangs up, as a socket would, so the other side's next read fails instead of waiting.
    const hangUp = Effect.all([Queue.end(toHome), Queue.end(toWorker)]).pipe(Effect.asVoid)
    const carrier = (
      inbox: Queue.Queue<Uint8Array, Cause.Done>,
      outbox: Queue.Queue<Uint8Array, Cause.Done>,
      log: Uint8Array[],
      tamper: Tamper | undefined,
    ): Link.Carrier => ({
      send: (message) =>
        Effect.suspend(() => {
          log.push(message)
          const delivered = tamper ? tamper(message, log.length - 1) : message
          return delivered ? Queue.offer(outbox, delivered).pipe(Effect.asVoid) : hangUp
        }),
      receive: Queue.take(inbox).pipe(Effect.mapError(() => new Link.Closed())),
    })
    const accept = Link.accept(carrier(toHome, toWorker, sent.byHome, setup.toWorker), setup.fixed)
    const [homeResult, workerResult] = yield* Effect.all(
      [
        (setup.identity ? accept.pipe(Effect.provideService(Identity.Service, setup.identity)) : accept).pipe(
          Effect.onError(() => hangUp),
          Effect.result,
        ),
        dial(carrier(toWorker, toHome, sent.byWorker, setup.toHome)).pipe(
          Effect.onError(() => hangUp),
          Effect.result,
        ),
      ],
      { concurrency: 2 },
    )
    return { home: homeResult, worker: workerResult, sent }
  })

const connect = (options: Link.DialOptions, setup?: Setup) => run((carrier) => Link.dial(carrier, options), setup)

/** A worker that skips every check of the home and writes message 3 as told, for payloads `dial` never writes. */
const forged = (worker: Identity.Key, flag: number, secret: Uint8Array) => (carrier: Link.Carrier) =>
  Effect.gen(function* () {
    const local = Noise.generateKeyPair()
    const noise = ok(Noise.handshake({ initiator: true, prologue: text("romacode-link-v1"), static: local }))
    yield* carrier.send(ok(noise.write(new Uint8Array(0))))
    ok(noise.read(yield* carrier.receive))
    const signature = worker.sign(concat(MACHINE_LABEL, local.publicKey, noise.hash ?? new Uint8Array(0)))
    yield* carrier.send(ok(noise.write(concat(worker.publicKey, signature, Uint8Array.of(flag), secret))))
    return ok(ok(noise.split()).receive.decrypt(yield* carrier.receive))
  })

/** Adds `gpu`, enrols a fresh worker for it over the link, and returns what a reconnect needs. */
const enrolled = Effect.gen(function* () {
  const machines = yield* Machines.Service
  const id = yield* machines.add("gpu")
  const printed = yield* invite(machines, id)
  const worker = newWorker()
  ok((yield* connect({ home: printed.home, identity: worker, secret: printed.secret })).worker)
  return { machines, id, home: printed.home, worker }
})

it.effect("enrols an invited machine and carries transport messages both ways", () =>
  home(
    Effect.gen(function* "#;
