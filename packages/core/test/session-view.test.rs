//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-view.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import path from "path"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { EventTable } from "@romacode/core/event/sql"
//   import { Location } from "@romacode/core/location"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionTable } from "@romacode/core/session/sql"
//   import { SessionStore } from "@romacode/core/session/store"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { DateTime, Effect, Layer } from "effect"
//   import { asc, eq } from "drizzle-orm"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { testEffect } from "./lib/effect"
//   import { globalProjectNode } from "./lib/project"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, SessionProjector.node, SessionStore.node, Session.node]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      Project.node.replace(globalProjectNode),
      SessionExecution.node.replace(SessionExecution.noopLayer),
    ],
  ),
)
const location = Location.Ref.make({ directory: AbsolutePath.make("/project") })

describe("Session.view", () => {
  it.effect("copies the latest idle time without changing session recency", () =>
    Effect.gen(function* () {
      const session = yield* Session.Service
      const bus = yield* Bus.Service
      const { db } = yield* Database.Service
      const created = yield* session.create({ location })

      expect(created.time.idle).toBeUndefined()
      expect(created.time.viewed).toBeUndefined()
      expect(created.outcome).toBeUndefined()

      yield* session.view({ sessionID: created.id, idle: 0 })
      expect((yield* session.get(created.id)).time.viewed).toBeUndefined()

      yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: created.id })
      const idle = yield* session.get(created.id)
      expect(idle.time.idle).toBeDefined()
      expect(idle.time.viewed).toBeUndefined()
      expect(idle.time.updated).toEqual(created.time.updated)
      expect(idle.outcome).toBe("succeeded")

      if (!idle.time.idle) return yield* Effect.die(new Error("Expected idle time"))
      yield* session.view({ sessionID: created.id, idle: DateTime.toEpochMillis(idle.time.idle) })
      const viewed = yield* session.get(created.id)
      if (!viewed.time.idle || !viewed.time.viewed) return yield* Effect.die(new Error("Expected attention times"))
      expect(viewed.time.viewed).toEqual(viewed.time.idle)
      expect(viewed.time.updated).toEqual(created.time.updated)
      expect(
        yield* db
          .select({ idle: SessionTable.time_idle, viewed: SessionTable.time_viewed })
          .from(SessionTable)
          .where(eq(SessionTable.id, created.id))
          .get(),
      ).toEqual({
        idle: DateTime.toEpochMillis(viewed.time.idle),
        viewed: DateTime.toEpochMillis(viewed.time.viewed),
      })
      expect((yield* session.list()).data.find((item) => item.id === created.id)?.time).toEqual(viewed.time)

      yield* session.view({ sessionID: created.id, idle: DateTime.toEpochMillis(viewed.time.idle) })
      expect((yield* session.get(created.id)).time).toEqual(viewed.time)

      yield* bus.publish(SessionEvent.Execution.Failed, {
        sessionID: created.id,
        error: { type: "unknown", message: "failed" },
      })
      const unread = yield* session.get(created.id)
      if (!unread.time.idle || !unread.time.viewed) return yield* Effect.die(new Error("Expected attention times"))
      expect(DateTime.toEpochMillis(unread.time.idle)).toBeGreaterThan(DateTime.toEpochMillis(unread.time.viewed))
      expect(unread.outcome).toBe("failed")
      expect((yield* session.messages({ sessionID: created.id, order: "asc" })).at(-1)).toMatchObject({
        type: "idle",
        outcome: "failed",
        error: { type: "unknown", message: "failed" },
      })

      yield* session.view({ sessionID: created.id, idle: DateTime.toEpochMillis(unread.time.idle) })
      expect((yield* session.get(created.id)).time.viewed).toEqual(unread.time.idle)

      yield* bus.publish(SessionEvent.Execution.Interrupted, { sessionID: created.id, reason: "shutdown" })
      expect((yield* session.get(created.id)).time.idle).toEqual(unread.time.idle)
      expect((yield* session.get(created.id)).outcome).toBe("failed")

      yield* bus.publish(SessionEvent.Execution.Interrupted, { sessionID: created.id, reason: "user" })
      const interrupted = yield* session.get(created.id)
      if (!interrupted.time.idle || !interrupted.time.viewed)
        return yield* Effect.die(new Error("Expected attention times"))
      expect(DateTime.toEpochMillis(interrupted.time.idle)).toBeGreaterThan(
        DateTime.toEpochMillis(interrupted.time.viewed),
      )
      expect(interrupted.outcome).toBe("interrupted")
      expect(
        (yield* db
          .select({ type: EventTable.type })
          .from(EventTable)
          .where(eq(EventTable.aggregate_id, created.id))
          .all()).filter((event) => event.type === Bus.versionedType(SessionEvent.Viewed.type, 1)),
      ).toHaveLength(2)
    }),
  )

  it.effect("keeps a newer completion unread when the viewed watermark is stale", () =>
    Effect.gen(function* () {
      const session = yield* Session.Service
      const bus = yield* Bus.Service
      const created = yield* session.create({ location })
      yield* bus.publish(SessionEvent.Execution.Succeeded, { sessionID: created.id })
      const observed = (yield* session.get(created.id)).time.idle
      if (!observed) return yield* Effect.die(new Error("Expected idle time"))

      // A failure commits between the viewer's observation and the viewed event.
      yield* bus.publish(SessionEvent.Execution.Failed, {
        sessionID: created.id,
        error: { type: "unknown", message: "failed" },
      })
      yield* session.view({ sessionID: created.id, idle: DateTime.toEpochMillis(observed) })
      const stale = yield* session.get(created.id)
      if (!stale.time.idle || !stale.time.viewed) return yield* Effect.die(new Error("Expected attention times"))
      expect(stale.time.viewed).toEqual(observed)
      expect(DateTime.toEpochMillis(stale.time.idle)).toBeGreaterThan(DateTime.toEpochMillis(stale.time.viewed))

      yield* session.view({ sessionID: created.id, idle: DateTime.toEpochMillis(stale.time.idle) + 1 })
      expect((yield* session.get(created.id)).time.viewed).toEqual(observed)

      // A duplicate stale watermark never regresses a newer acknowledgement.
      yield* session.view({ sessionID: created.id, idle: DateTime.toEpochMillis(stale.time.idle) })
      const acked = yield* session.get(created.id)
      expect"#;
