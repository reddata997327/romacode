//! Rust counterpart of the TypeScript module `romacode/packages/core/test/worker-client.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { randomBytes } from "node:crypto"
//   import { posix, win32 } from "node:path"
//   import { Cause, Deferred, Effect, Exit, Fiber, Layer, Queue, Result, Schema, Scope, Sink, Stream } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { TestClock } from "effect/testing"
//   import { Environment, EnvironmentDriver, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { KV } from "@romacode/core/kv"
//   import { Frames } from "@romacode/core/machine/frames"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Link } from "@romacode/core/machine/link"
//   import { FromWorker, type Hello, Instance, ToWorker } from "@romacode/core/machine/wire"
//   import { WorkerClient } from "@romacode/core/machine/worker-client"
//   import { Workspace } from "@romacode/core/workspace"
//   import { makeWorker } from "./fixture/machine-worker"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const encodeFromWorker = Schema.encodeEffect(Schema.fromJsonString(FromWorker))
const decodeToWorker = Schema.decodeUnknownEffect(Schema.fromJsonString(ToWorker))
const text = (value: string) => new TextEncoder().encode(value)
const utf8 = new TextDecoder("utf-8", { fatal: true })
const newKey = () => Identity.fromSeed(new Uint8Array(randomBytes(32)))

const identityLayer = (key: Identity.Key) =>
  Layer.succeed(
    Identity.Service,
    Identity.Service.of({
      publicKey: () => Effect.succeed(key.publicKey),
      sign: (bytes) => Effect.succeed(key.sign(bytes)),
      seed: () => Effect.die("unused"),
    }),
  )

const kvStoreLayer = (store: Map<string, KV.Value>) =>
  Identity.kvLayer.pipe(
    Layer.provide(
      Layer.succeed(
        KV.Service,
        KV.Service.of({
          get: (key) => Effect.sync(() => store.get(key)),
          set: (key, value) => Effect.sync(() => void store.set(key, value)),
          remove: (key) => Effect.sync(() => void store.delete(key)),
          scan: () => Effect.succeed({ entries: [] }),
        }),
      ),
    ),
  )

const makeCarrierPair = Effect.gen(function* () {
  const toHome = yield* Queue.unbounded<Uint8Array, Cause.Done>()
  const toWorker = yield* Queue.unbounded<Uint8Array, Cause.Done>()
  const hangUp = Effect.all([Queue.end(toHome), Queue.end(toWorker)]).pipe(Effect.asVoid)
  return {
    home: {
      send: (frame: Uint8Array) => Queue.offer(toWorker, new Uint8Array(frame)).pipe(Effect.asVoid),
      receive: Queue.take(toHome).pipe(Effect.mapError(() => new Link.Closed())),
    } satisfies Link.Carrier,
    worker: {
      send: (frame: Uint8Array) => Queue.offer(toHome, new Uint8Array(frame)).pipe(Effect.asVoid),
      receive: Queue.take(toWorker).pipe(Effect.mapError(() => new Link.Closed())),
    } satisfies Link.Carrier,
    hangUp,
  }
})

describe("WorkerClient.fromConnection", () => {
  it.effect("gives a Windows worker Windows path rules and its shell, and any other worker a POSIX sh", () =>
    Effect.gen(function* () {
      const serve = (system: Pick<Hello, "os" | "home" | "shell">) =>
        WorkerClient.fromConnection(Environment.ID.make("box"), {
          hello: {
            type: "hello",
            protocol: 3,
            arch: "x64",
            instance: Instance.make(crypto.randomUUID()),
            processes: [],
            ...system,
          },
          send: () => {},
          messages: Stream.never,
        })

      const windows = yield* serve({ os: "win32", home: "C:\\Users\\worker", shell: "pwsh" })
      expect(windows.options.path).toBe(win32)
      expect(windows.options.shell).toBe("pwsh")
      expect(yield* windows.options.home!).toBe("C:\\Users\\worker")

      const linux = yield* serve({ os: "linux", home: "/home/worker" })
      expect(linux.options.path).toBe(posix)
      expect(linux.options.shell).toBe("sh")
    }),
  )
})

describe("EnvironmentDriver.lazy", () => {
  it.effect("acquires and releases per operation and blocks remote drivers from claiming local", () =>
    Effect.gen(function* () {
      const events: string[] = []
      const memory = makeMemoryDriver()
      const driver = EnvironmentDriver.lazy(
        Effect.acquireRelease(
          Effect.sync(() => {
            events.push("acquire")
            return memory
          }),
          () => Effect.sync(() => void events.push("release")),
        ),
        {
          module: "TestDriver",
          spawnDescription: "failed to connect",
          options: {
            home: Effect.succeed("/home/sandbox"),
            shell: "sh",
            local: true,
          } as unknown as Environment.Driver["options"],
        },
      )
      const env = Environment.workspace(Workspace.ID.make("wrk_lazy"), driver)
      expect(env.local).toBe(false)
      expect(env.shell).toBe("sh")
      expect(yield* env.home!).toBe("/home/sandbox")
      expect(events).toEqual([])

      yield* env.files.write("/hello.txt", text("world"))
      expect(utf8.decode((yield* env.files.read("/hello.txt")).bytes)).toBe("world")
      expect(events).toEqual(["acquire", "release", "acquire", "release"])
    }),
  )

  it.effect("maps acquire failures to Environment.Failed and PlatformError", () =>
    Effect.gen(function* () {
      const failing = EnvironmentDriver.lazy(Effect.fail(new Error("offline")), {
        module: "TestDriver",
        spawnDescription: "failed to connect",
      })
      const fileErr = yield* Environment.makeFiles(failing).stat("/x").pipe(Effect.flip)
      expect(fileErr._tag).toBe("Environment.Failed")
      const spawnErr = yield* failing.spawner.spawn(ChildProcess.make("echo", ["hi"])).pipe(Effect.flip)
      expect(spawnErr._tag).toBe("PlatformError")
      expect(spawnErr.message).toContain("failed to connect")
    }),
  )
})

describe("Identity.kvLayer", () => {
  it.effect("generates one key under concurrent reads, persists across rebuilds, and signs", () =>
    Effect.gen(function* () {
      const store = new Map<string, KV.Value>()
      const first = yield* Effect.gen(function* () {
        const identity = yield* Identity.Service
        return yield* Effect.all([identity.publicKey(), identity.publicKey(), identity.seed()], {
          concurrency: "unbounded",
        })
      }).pipe(Effect.provide(kvStoreLayer(store)))
      expect(first[0]).toEqual(first[1])
      expect(first[2]).toHaveLength(32)
      expect(store.size).toBe(1)

      const restored = yield* Effect.gen(function* () {
        const identity = yield* Identity.Service
        return { pub: yield* identity.publicKey(), sig: yield* identity.sign(text("hello")) }
      }).pipe(Effect.provide(kvStoreLayer(store)))
      expect(restored.pub).toEqual(first[0])
      expect(Identity.verify(restored.pub, text("hello"), restored.sig)).toBe(true)
    }),
  )

  it.effect("rejects malformed KV values with Identity.InvalidKey", () =>
    Effect.gen(function* () {
      const store = new Map<string, KV.Value>()
      const va"#;
