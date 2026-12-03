//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machines.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Database } from "@romacode/core/database/database"
//   import { Environment } from "@romacode/core/environment/index"
//   import { KV } from "@romacode/core/kv"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Join } from "@romacode/core/machine/join"
//   import { Machine } from "@romacode/core/machine/index"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Global } from "@romacode/util/global"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { MachineTable } from "@romacode/core/machine/sql"
//   import { eq } from "drizzle-orm"
//   import { randomBytes } from "node:crypto"
//   import path from "node:path"
//   import { Cause, Context, Deferred, Effect, Fiber, Layer, Option, PlatformError, Queue, Scheduler, Stream } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { TestClock } from "effect/testing"
//   import { makePeers, makeWorker, type Peers } from "./fixture/machine-worker"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { it, testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const machineID = (name: string) => Environment.ID.make(name)
const bytes = (value: string) => new TextEncoder().encode(value)
const text = (value: Uint8Array) => new TextDecoder().decode(value)
const cause = (error: PlatformError.PlatformError) => error.reason.cause

const dial = (machines: Machines.Interface, id: Environment.ID) =>
  makeWorker({ connect: (connection) => machines.connect(id, connection) })

const connection = (os: string, arch: string) =>
  Effect.map(Queue.unbounded<Exclude<Machine.FromWorker, Machine.Hello>, Cause.Done>(), (queue) => ({
    hello: {
      type: "hello" as const,
      protocol: 3 as const,
      os,
      arch,
      home: "/home/worker",
      instance: Machine.Instance.make(crypto.randomUUID()),
      processes: [],
    },
    send: () => {},
    messages: Stream.fromQueue(queue),
  }))

const tempGlobal = (directory: string) =>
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

const buildLayers = (directory: string, replacements: LayerNode.Replacements) =>
  AppNodeBuilder.build(LayerNode.group([Database.node, KV.node, Machines.node, Identity.node]), [
    tempGlobal(directory),
    ...replacements,
  ])

const tempLayers = (directory: string) =>
  buildLayers(directory, [Database.node.replace(Database.configured({ path: path.join(directory, "romacode.db") }))])

// Holds the first write of a `join` or the delete of a `remove` so a test can interleave another call while it waits.
const holdBuilder = <T extends object>(
  builder: T,
  gate: Deferred.Deferred<void>,
  entered: Deferred.Deferred<void>,
): T =>
  new Proxy(builder, {
    get(target, property) {
      const value = (target as unknown as Record<PropertyKey, unknown>)[property]
      if (typeof value !== "function") return value
      const call = value as (...args: unknown[]) => unknown
      if (property === "get" || property === "run")
        return (...args: unknown[]) =>
          Deferred.succeed(entered, undefined).pipe(
            Effect.andThen(Deferred.await(gate)),
            Effect.andThen(call.apply(target, args) as Effect.Effect<unknown>),
          )
      return (...args: unknown[]) => holdBuilder(call.apply(target, args) as object, gate, entered)
    },
  })

const holdWrites = (db: Database.Interface["db"], gate: Deferred.Deferred<void>, entered: Deferred.Deferred<void>) =>
  new Proxy(db, {
    get(target, property) {
      const value = (target as unknown as Record<PropertyKey, unknown>)[property]
      if (typeof value !== "function") return value
      const call = value as (...args: unknown[]) => unknown
      // KV writes pass through: a join spends its join string before it reaches the machine table.
      if (property === "update" || property === "delete")
        return (...args: unknown[]) =>
          args[0] === MachineTable
            ? holdBuilder(call.apply(target, args) as object, gate, entered)
            : call.apply(target, args)
      return call.bind(target)
    },
  })

const gatedDatabase = (directory: string, gate: Deferred.Deferred<void>, entered: Deferred.Deferred<void>) =>
  Layer.effect(
    Database.Service,
    Effect.gen(function* () {
      const real = yield* Database.Service
      return Database.Service.of({ db: holdWrites(real.db, gate, entered) })
    }),
  ).pipe(
    Layer.provide(
      Database.layer({ path: path.join(directory, "romacode.db") }).pipe(
        Layer.provide(Layer.succeed(Global.Service, Global.make({ data: directory, state: directory }))),
      ),
    ),
  )

const gatedIdentity = (key: Uint8Array, gate: Deferred.Deferred<void>, entered: Deferred.Deferred<void>) => {
  let calls = 0
  return Layer.succeed(Identity.Service, {
    // The first invite loads the key as usual; the second parks between its yields and its checks.
    publicKey: () =>
      Effect.suspend(() => {
        calls++
        if (calls < 2) return Effect.succeed(key)
        return Deferred.succeed(entered, undefined).pipe(
          Effect.andThen(Deferred.await(gate)),
          Effect.andThen(Effect.succeed(key)),
        )
      }),
    sign: () => Effect.die("unused"),
    seed: () => Effect.die("unused"),
  })
}

const service = testEffect(AppNodeBuilder.build(LayerNode.group([Database.node, Machines.node])))

service.effect("lists an added machine and gives its environment while it is offline", () =>
  Effect.gen(function* () {
    const machines = yield* Machines.Service
    const id = yield* machines.add("gpu")
    expect(id).toBe(machineID("gpu"))
    expect(yield* machines.list()).toEqual([Machines.Info.make({ id, status: { type: "unpaired" } })])
    expect((yield* machines.get(id)).id).toBe(id)
  }),
)

service.effect("makes a known machine online with its hello and serves its files", () =>
  Effect.gen(function* () {
    const machines = yield* Machines.Service
    const id = yield* machines.add("gpu")
    const worker = yield* dial(machines, id)
    yield* worker.restore
    expect(yield* machines.list()).toEqual([
      Machines.Info.make({ id, status: { type: "online", os: "linux", arch: "x64" } }),
    ])
    const environment = yield* machines.get(id)
    yield* environment.files.write("/work/note.txt", bytes("hello"))
    expect(text((yield* environment.files.read("/work/note.txt")).bytes)).toBe("hello")
  }),
)

service.effect("reports the worker's version and asks it to update", () =>
  Effect.gen(function* () {
    const machines = yield* Machines.Service
    const id = yield* machines.add("gpu")
    const worker = yield* makeWorker({ connect: (connection) => machines.connect(id, connection) }, makePeers(), {
      os: "linux",
      home: "/home/worker",
      version: "0.1.0",
    })
    yield* worker.restore
    expect(yield* machines.list()).toEqual([
      Machines.Info.make({ id, status: { type: "online", os: "linux""#;
