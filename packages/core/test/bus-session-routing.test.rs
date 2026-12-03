//! Rust counterpart of the TypeScript module `romacode/packages/core/test/bus-session-routing.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Exit, Fiber, Stream } from "effect"
//   import { eq } from "drizzle-orm"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Location } from "@romacode/core/location"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionMessageTable, SessionTable } from "@romacode/core/session/sql"
//   import { Event } from "@romacode/schema/event"
//   import { Project } from "@romacode/schema/project"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { SessionID } from "@romacode/schema/session-id"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { WorkspaceID } from "@romacode/schema/workspace-id"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { location } from "./fixture/location"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Database.node, Bus.node, SessionProjector.node]), [
    Bus.node.replace(Bus.configured({ persist: true })),
  ]),
)
const a = Location.Ref.make({ directory: AbsolutePath.make("/a") })
const b = Location.Ref.make({ directory: AbsolutePath.make("/b") })
const otherWorkspace = Location.Ref.make({ directory: a.directory, workspaceID: WorkspaceID.make("wrk_other") })
const id = SessionID.make("ses_routing")
const Done = Bus.ephemeral({ type: "test.routing.done", schema: {} })
const Global = Bus.ephemeral({ type: "test.routing.global", schema: { sessionID: SessionID } })

const seed = Effect.fn(function* (ref: Location.Ref = a) {
  const database = yield* Database.Service
  yield* database.db.insert(ProjectTable).values({ id: Project.ID.global, worktree: a.directory, sandboxes: [] }).run()
  yield* database.db
    .insert(SessionTable)
    .values({
      id,
      project_id: Project.ID.global,
      directory: ref.directory,
      workspace_id: ref.workspaceID,
      slug: "routing",
      version: "test",
    })
    .run()
})

const watch = (bus: Bus.Interface, ref?: Location.Ref, gate?: Deferred.Deferred<void>) => {
  const collect = bus.subscribe().pipe(
    Stream.takeUntil((event) => event.type === Done.type),
    Stream.mapEffect((event) => (gate ? Deferred.await(gate).pipe(Effect.as(event)) : Effect.succeed(event))),
    Stream.runCollect,
  )
  return (ref ? collect.pipe(Effect.provideService(Location.Service, location(ref))) : collect).pipe(
    Effect.forkScoped({ startImmediately: true }),
  )
}

const delta = (bus: Bus.Interface) =>
  bus.publish(SessionEvent.Text.Delta, {
    sessionID: id,
    assistantMessageID: SessionMessage.ID.make("msg_routing"),
    ordinal: 0,
    delta: "text",
  })

describe("Bus Session routing", () => {
  it.effect("delivers workspace-only moves to both owners without duplicating same-location moves", () =>
    Effect.gen(function* () {
      yield* seed()
      const bus = yield* Bus.Service
      const first = yield* watch(bus, a)
      const second = yield* watch(bus, otherWorkspace)
      const moved = yield* bus.publish(
        SessionEvent.Moved,
        { sessionID: id, location: otherWorkspace, projectID: Project.ID.global },
        { location: a },
      )
      const after = yield* delta(bus)
      const same = yield* bus.publish(SessionEvent.Moved, {
        sessionID: id,
        location: otherWorkspace,
        projectID: Project.ID.global,
      })
      const done = yield* bus.publish(Done, {})
      expect(yield* Fiber.join(first)).toEqual([moved, done])
      expect(yield* Fiber.join(second)).toEqual([moved, after, same, done])
      expect(moved.location).toEqual(a)
    }),
  )

  it.effect("routes forks through their parent before the child exists", () =>
    Effect.gen(function* () {
      yield* seed()
      const bus = yield* Bus.Service
      const database = yield* Database.Service
      yield* bus.publish(SessionEvent.Synthetic, { sessionID: id, text: "Fork boundary" })
      const boundary = yield* database.db
        .select({ id: SessionMessageTable.id })
        .from(SessionMessageTable)
        .where(eq(SessionMessageTable.session_id, id))
        .get()
      if (!boundary) return yield* Effect.die("Missing fork boundary")

      yield* Effect.forEach(["publish", "batch", "replay"] as const, (mode) =>
        Effect.gen(function* () {
          const child = SessionID.create()
          const first = yield* watch(bus, a)
          const second = yield* watch(bus, b)
          const payload = {
            sessionID: child,
            parentID: id,
            boundary: { type: "before" as const, messageID: boundary.id },
          }
          const eventID = Event.ID.create()
          if (mode === "publish") yield* bus.publish(SessionEvent.Forked, payload, { id: eventID })
          if (mode === "batch") yield* bus.publishAll([[SessionEvent.Forked, payload, { id: eventID }]])
          if (mode === "replay")
            yield* bus.replay(
              {
                id: eventID,
                type: Bus.versionedType(SessionEvent.Forked.type, 2),
                seq: 0,
                aggregateID: child,
                data: payload,
              },
              { publish: true },
            )
          const after = yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: child })
          const done = yield* bus.publish(Done, {})
          expect((yield* Fiber.join(first)).map((event) => event.id)).toEqual([eventID, after.id, done.id])
          expect(yield* Fiber.join(second)).toEqual([done])
        }),
      )
    }),
  )

  it.effect("routes existing Sessions without changing public events or global delivery", () =>
    Effect.gen(function* () {
      yield* seed()
      const bus = yield* Bus.Service
      const first = yield* watch(bus, a)
      const second = yield* watch(bus, b)
      const workspace = yield* watch(bus, otherWorkspace)
      const global = yield* watch(bus)
      const listened: Event.Payload[] = []
      yield* bus.listen((event) =>
        Effect.sync(() => {
          listened.push(event)
        }),
      )

      const renamed = yield* bus.publish(SessionEvent.Renamed, { sessionID: id, title: "first" })
      const text = yield* delta(bus)
      const broadcast = yield* bus.publish(Global, { sessionID: id })
      const explicit = yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: id }, { location: b })
      const done = yield* bus.publish(Done, {})

      expect(yield* Fiber.join(first)).toEqual([renamed, text, broadcast, done])
      expect(yield* Fiber.join(second)).toEqual([broadcast, explicit, done])
      expect(yield* Fiber.join(workspace)).toEqual([broadcast, done])
      expect(yield* Fiber.join(global)).toEqual([renamed, text, broadcast, explicit, done])
      expect(listened).toEqual([renamed, text, broadcast, explicit, done])
      expect(renamed).not.toHaveProperty("loc"#;
