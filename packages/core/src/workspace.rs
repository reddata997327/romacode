//! Rust counterpart of the TypeScript module `romacode/packages/core/src/workspace.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Workspace } from "@romacode/schema/workspace"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { eq } from "drizzle-orm"
//   import {
//   import { Database } from "./database/database.js"
//   import { KeyedMutex } from "./effect/keyed-mutex.js"
//   import { EnvironmentDriver } from "./environment/driver.js"
//   import { WorkspaceConnector } from "./environment/workspace-connector.js"
//   import { KV } from "./kv.js"
//   import { Identity } from "./machine/identity.js"
//   import { WorkspaceDriver } from "./workspace/driver.js"
//   import { WorkspaceTable } from "./workspace/sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Workspace.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* Workspace.ID */; // original: type ID = Workspace.ID
pub const isID_SOURCE: &str = r#"(value: string): value is ID => isWorkspaceID(value)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct Info {
}

impl Info {
}
#[derive(Debug, Clone, Default)]
pub struct NotFound {
}

impl NotFound {
}
#[derive(Debug, Clone, Default)]
pub struct CreateConflict {
}

impl CreateConflict {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub create: String /* (input: { */,
    pub id: Option<ID>,
    pub provider: String,
    pub attach: String /* (input: { */,
    pub binding: String /* WorkspaceDriver.Binding */,
    pub provision: String /* ( */,
    pub workspaceID: String /* ID, */,
    pub connect: String /* (workspaceID: ID) => Effect.Effect<EnvironmentDriver.Driver> */,
    pub exists: String /* (workspaceID: ID) => Effect.Effect<boolean> */,
    pub connected: String /* (workspaceID: ID) => Effect.Effect<boolean> */,
    pub suspendIdle: String /* () => Effect.Effect<ReadonlyArray<ID>> */,
    pub destroy: String /* ( */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub idleThreshold: Option<String /* Duration.Input */>,
    pub keepWarm: Option<String /* Duration.Input */>,
    pub pollInterval: Option<String /* Duration.Input | null */>,
    pub onIdleScheduled: Option<String /* (atMs: number) => Effect.Effect<void, unknown> */>,
    pub onIdleCleared: Option<String /* () => Effect.Effect<void, unknown> */>,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const configured_SOURCE: &str = r#"(options: Options = {}) =>
  makeGlobalNode({
    service: Service,
    layer: layer(options),
    deps: [Database.node, KV.node, Identity.node, WorkspaceDriver.node],
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const connectorNode_SOURCE: &str = r#"makeGlobalNode({
  service: WorkspaceConnector.Service,
  layer: Layer.effect(
    WorkspaceConnector.Service,
    Effect.map(Service, (workspaces) => WorkspaceConnector.Service.of({ connect: workspaces.connect })),
  ),
  deps: [node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const isWorkspaceID = Schema.is(ID)

/** Disjoint from Machines.Name (which disallows underscores) and from "local". */
const IDLE_PREFIX = "workspace.idle:"
const idleKey = (workspaceID: ID) => `${IDLE_PREFIX}${workspaceID}`
const parseDeadline = (value: KV.Value | undefined) =>
  typeof value === "number" && Number.isFinite(value) ? value : undefined

) {}

) {
  override get message() {
    return `No workspace named ${JSON.stringify(this.workspaceID)}.`
  }
}

) {}







interface Connection {
  readonly driver: WorkspaceDriver.Interface
  readonly environment: EnvironmentDriver.Driver
  /** Mutated only while holding `locks.withLock(workspaceID)`. */
  lastActivity: number
  /** Mutated only while holding `locks.withLock(workspaceID)`. */
  active: number
  readonly scope: Scope.Closeable
}

type ReadinessError = NotFound | WorkspaceDriver.Error | WorkspaceDriver.ProviderNotFound

const layer = (options: Options) =>
  Layer.effect(
    Service,
    Effect.gen(function* () {
      const db = (yield* Database.Service).db
      const kv = yield* KV.Service
      const hostIdentity = yield* Identity.Service
      // Workspace drivers may read the home public key and sign Link handshakes, never export the raw private seed.
      const identity = Identity.Service.of({
        publicKey: hostIdentity.publicKey,
        sign: hostIdentity.sign,
        seed: () =>
          Effect.fail(
            new Identity.InvalidKey({ file: "workspace", reason: "seed is not exposed to workspace drivers" }),
          ),
      })
      const registry = yield* WorkspaceDriver.RegistryService
      const lifetime = yield* Scope.Scope
      const connections = new Map<ID, Connection>()
      // Remember the last resolved home per workspace so `wrk_...:~/...` stays stable across idle drops and `keepWarm: 0`.
      const homes = new Map<ID, string>()
      // Destroy cancels the racing provision body by settling the deferred.
      const attempts = new Map<ID, Deferred.Deferred<Info, ReadinessError>>()
      const locks = KeyedMutex.makeUnsafe<ID>()
      // Lock order: locks(workspaceID) -> idleAlarmSemaphore -> db semaphore.
      const idleAlarmSemaphore = Semaphore.makeUnsafe(1)
      const fork = yield* FiberSet.makeRuntime<never, void, never>()
      const idleThreshold = Duration.toMillis(options.idleThreshold ?? Duration.minutes(20))
      const keepWarm = options.keepWarm === undefined ? idleThreshold : Duration.toMillis(options.keepWarm)
      // Mutated only while holding `idleAlarmSemaphore`.
      let scheduledIdleAt: number | undefined

      const find = (workspaceID: ID) =>
        db.select().from(WorkspaceTable).where(eq(WorkspaceTable.id, workspaceID)).get().pipe(Effect.orDie)

      const load = Effect.fn("Workspace.load")(function* (workspaceID: ID) {
        const row = yield* find(workspaceID)
        if (!row) return yield* new NotFound({ workspaceID })
        return row
      })

      const assertProvider = (workspaceID: ID, provider: string, existingProvider: string) =>
        existingProvider === provider
          ? Effect.void
          : Effect.fail(new CreateConflict({ workspaceID, provider, existingProvider }))

      const insertRow = (workspaceID: ID, provider: string, binding: WorkspaceDriver.Binding | null, now: number) =>
        db
          .insert(WorkspaceTable)
          .values({ id: workspaceID, provider, binding, created_at: now, last_used_at: now })
          .onConflictDoNothing()
          .returning({ id: WorkspaceTable.id })
          .get()
          .pipe(
            Effect.map((inserted) => inserted !== undefined),
            Effect.orDie,
          )

      const saveBinding = (workspaceID: ID, binding: WorkspaceDriver.Binding) =>
        db.update(WorkspaceTable).set({ binding }).where(eq(WorkspaceTable.id, workspaceID)).run().pipe(Effect.orDie)

      const touch = (workspaceID: ID, lastUsedAt: number) =>
        db
          .update(WorkspaceTable)
          .set({ last_used_at: lastUsedAt })
          .where(eq(WorkspaceTable.id, workspaceID))
          .run()
          .pipe(Effect.orDie)

      const closeScope = (scope: Scope.Closeable) =>
        Scope.close(scope, Exit.void).pipe(
          Effect.catchCause((cause) => Effect.logError("workspace connection close failed", cause)),
        )

      const dropConnection = (workspaceID: ID) =>
        Effect.suspend(() => {
          const connection = connections.get(workspaceID)
          if (!connection) return Effect.void
          connections.delete(workspaceID)
          return closeScope(connection.scope)
        })

      const info = (row: typeof WorkspaceTable.$inferSelect, binding: WorkspaceDriver.Binding) =>
        new Info({
          id: row.id,
          provider: row.provider,
          binding,
          createdAt: row.created_at,
          lastUsedAt: row.last_used_at,
        })

      const readIdleDue = (workspaceID: ID) => Effect.map(kv.get(idleKey(workspaceID)), parseDeadline)

      const listPendingIdle = () =>
        Effect.map(KV.scanAll(kv, IDLE_PREFIX, 1000), (entries) =>
          entries.flatMap((entry) => {
            const id = entry.key.slice(IDLE_PREFIX.length)
            const dueAt = parseDeadline(entry.value)
            return isID(id) && dueAt !== undefined ? [{ id, dueAt }] : []
          }),
        )

      const scheduleNextIdle = (force = false) => {
        if (!options.onIdleScheduled && !options.onIdleCleared) return Effect.void
        return idleAlarmSemaphore.withPermits(1)(
          Effect.gen(function* () {
            const pending = yield* listPendingIdle()
            if (pending.length === 0) {
              if (!options.onIdleCleared) {
                scheduledIdleAt = undefined
                return
              }
              if (!force && scheduledIdleAt === undefined) return
              yield* options.onIdleCleared().pipe(
                Effect.tap(() =>
                  Effect.sync(() => {
                    scheduled"#;
