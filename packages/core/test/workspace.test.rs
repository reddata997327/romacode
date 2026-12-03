//! Rust counterpart of the TypeScript module `romacode/packages/core/test/workspace.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { beforeEach, expect } from "bun:test"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Database } from "@romacode/core/database/database"
//   import { sqliteLayer } from "@romacode/core/database/sqlite.workerd"
//   import { Failed, makeFiles, makeMemoryDriver, NotFound } from "@romacode/core/environment/index"
//   import { Identity } from "@romacode/core/machine/identity"
//   import { Workspace } from "@romacode/core/workspace"
//   import { WorkspaceDriver } from "@romacode/core/workspace/driver"
//   import { WorkspaceTable } from "@romacode/core/workspace/sql"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { eq } from "drizzle-orm"
//   import { Deferred, Effect, Fiber, Layer, Sink, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { ChildProcess } from "effect/process"
//   import { ExitCode, make as makeSpawner, makeHandle, ProcessId } from "effect/process/ChildProcessSpawner"
//   import { makeDurableObjectStorage } from "./fixture/durable-object-storage"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const calls: Array<{ readonly operation: string; readonly binding?: WorkspaceDriver.Binding | null }> = []
const memory = makeMemoryDriver()
let failConnect = false
let create: WorkspaceDriver.Interface["create"] = ({ workspaceID }) =>
  Effect.succeed({ binding: { workspaceID, generation: 0 } })
let connectDriver: WorkspaceDriver.Interface["connect"] = () => Effect.succeed(memory)

const driver = WorkspaceDriver.make({
  create: (input) => {
    calls.push({ operation: "create" })
    return create(input)
  },
  connect: (input) => {
    calls.push({ operation: "connect", binding: input.binding })
    if (failConnect) return Effect.fail(new WorkspaceDriver.Error({ message: "wake failed" }))
    return connectDriver(input)
  },
  suspendForIdle: ({ binding, saveBinding }) => {
    calls.push({ operation: "suspendForIdle", binding })
    return saveBinding({ ...binding, generation: Number(binding.generation) + 1, suspended: true })
  },
  destroy: ({ binding }) => {
    calls.push({ operation: "destroy", binding })
    return Effect.void
  },
})

const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Workspace.configured({ idleThreshold: "5 minutes", pollInterval: "1 minute" })]),
    [WorkspaceDriver.node.replace(WorkspaceDriver.registryNode({ fake: driver, other: driver }))],
  ),
)

beforeEach(() => {
  calls.splice(0)
  failConnect = false
  create = ({ workspaceID }) => Effect.succeed({ binding: { workspaceID, generation: 0 } })
  connectDriver = () => Effect.succeed(memory)
})

const gateCreate = Effect.fnUntraced(function* () {
  const started = yield* Deferred.make<void>()
  const release = yield* Deferred.make<void>()
  create = ({ workspaceID }) =>
    Deferred.succeed(started, undefined).pipe(
      Effect.andThen(Deferred.await(release)),
      Effect.as({ binding: { workspaceID, generation: 0 } }),
    )
  return { started, release }
})

it.effect("rejects unregistered workspace providers", () =>
  Effect.gen(function* () {
    const registry = WorkspaceDriver.registry({ fake: driver })

    for (const provider of ["missing", "constructor", "toString", "__proto__"]) {
      expect(yield* registry.get(provider).pipe(Effect.flip)).toEqual(
        new WorkspaceDriver.ProviderNotFound({ provider }),
      )
    }
  }),
)

it.effect("creates and persists an ID without provisioning", () =>
  Effect.gen(function* () {
    const workspace = yield* Workspace.Service
    const workspaceID = yield* workspace.create({ provider: "fake" })

    expect(workspaceID.startsWith("wrk_")).toBe(true)
    expect(calls).toEqual([])
    expect(
      yield* Database.Service.use(({ db }) =>
        db.select().from(WorkspaceTable).where(eq(WorkspaceTable.id, workspaceID)).get(),
      ).pipe(Effect.orDie),
    ).toMatchObject({ id: workspaceID, provider: "fake", binding: null })
  }),
)

it.effect("reuses a caller-supplied ID with the same provider", () =>
  Effect.gen(function* () {
    const workspace = yield* Workspace.Service
    const id = Workspace.ID.create()

    expect(yield* workspace.create({ id, provider: "fake" })).toBe(id)
    expect(yield* workspace.create({ id, provider: "fake" })).toBe(id)
    expect(
      yield* Database.Service.use(({ db }) =>
        db.select().from(WorkspaceTable).where(eq(WorkspaceTable.id, id)).all(),
      ).pipe(Effect.orDie),
    ).toHaveLength(1)
    expect(calls).toEqual([])
  }),
)

it.effect("rejects a caller-supplied ID already assigned to another provider", () =>
  Effect.gen(function* () {
    const workspace = yield* Workspace.Service
    const id = Workspace.ID.create()
    yield* workspace.create({ id, provider: "fake" })

    expect(yield* workspace.create({ id, provider: "other" }).pipe(Effect.flip)).toEqual(
      new Workspace.CreateConflict({ workspaceID: id, provider: "other", existingProvider: "fake" }),
    )
  }),
)

it.effect("resolves an existing caller-supplied ID before provider lookup", () =>
  Effect.gen(function* () {
    const workspace = yield* Workspace.Service
    const id = Workspace.ID.create()
    yield* Database.Service.use(({ db }) =>
      db
        .insert(WorkspaceTable)
        .values({ id, provider: "missing", binding: null, created_at: 0, last_used_at: 0 })
        .run(),
    ).pipe(Effect.orDie)

    expect(yield* workspace.create({ id, provider: "missing" })).toBe(id)
    expect(yield* workspace.create({ id, provider: "another-missing" }).pipe(Effect.flip)).toEqual(
      new Workspace.CreateConflict({
        workspaceID: id,
        provider: "another-missing",
        existingProvider: "missing",
      }),
    )
  }),
)

it.effect("reports whether destroy removed an existing workspace", () =>
  Effect.gen(function* () {
    const workspace = yield* Workspace.Service
    const workspaceID = yield* workspace.create({ provider: "fake" })

    expect(yield* workspace.destroy(workspaceID)).toEqual({ destroyed: true })
    expect(yield* workspace.destroy(workspaceID)).toEqual({ destroyed: false })
    expect(calls).toEqual([{ operation: "destroy", binding: null }])
  }),
)

it.effect("starts eager provisioning in the background and lets callers join it", () =>
  Effect.gen(function* () {
    const workspace = yield* Workspace.Service
    const workspaceID = yield* workspace.create({ provider: "fake" })
    const gate = yield* gateCreate()

    const eager = yield* workspace.provision(workspaceID).pipe(Effect.forkScoped({ startImmediately: true }))
    yield* Deferred.await(gate.started)
    const waiter = yield* workspace.provision(workspaceID).pipe(Effect.forkScoped({ startImmediately: true }))
    yield* Effect.yieldNow
    expect(calls.map((call) => call.operation)).toEqual(["create"])

    yield* Deferred.succeed(gate.release, undefined)
    const [eagerResult, waiterResult] = yield* Effect.all([Fiber.join(eager), Fiber.join(waiter)])
    expect(eagerResult).toEqual(waiterResult)
    expect(eagerResult.binding).toEqual({ workspaceID, generation: 0 })
  }),
)

it.effect("starts lazy"#;
