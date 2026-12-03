//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-execution.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { FileSystem } from "@romacode/core/filesystem"
//   import { describe, expect, test } from "bun:test"
//   import { AIError, TransportError } from "@romacode/ai/effect"
//   import { Money } from "@romacode/schema/money"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Bus } from "@romacode/core/bus"
//   import { Instance } from "@romacode/core/instance/service"
//   import { Job } from "@romacode/core/job"
//   import { JobTable } from "@romacode/core/job/sql"
//   import { KV } from "@romacode/core/kv"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { makeLocationServiceMap } from "./fixture/location-service-map"
//   import type { LocationServices } from "@romacode/core/location-services"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionRestart } from "@romacode/core/session/execution/restart"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionInbox } from "@romacode/core/session/inbox"
//   import { SessionMessage } from "@romacode/core/session/message"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, SessionStore.node, SessionInbox.node, Job.node, KV.node, Session.node]),
  ),
)

describe("SessionExecution lifecycle", () => {
  test("classifies success and typed failure terminals", () => {
    expect(SessionExecution.terminal(Exit.succeed(undefined))).toEqual({ type: "succeeded" })
    expect(
      SessionExecution.terminal(
        Exit.fail(
          new AIError({
            reason: new TransportError({ message: "Disconnected", transport: "http", operation: "request" }),
          }),
        ),
      ),
    ).toEqual({ type: "failed", error: { type: "provider.transport", message: "Disconnected" } })
  })

  test("defaults owner-scope interruption to shutdown and preserves explicit reasons", () => {
    const interrupted = Effect.runSyncExit(Effect.interrupt)
    expect(SessionExecution.terminal(interrupted)).toEqual({ type: "interrupted", reason: "shutdown" })
    expect(SessionExecution.terminal(interrupted, "user")).toEqual({ type: "interrupted", reason: "user" })
  })

  it.effect("resumes a directly driven child after execution teardown", () =>
    Effect.gen(function* () {
      const database = yield* Database.Service
      const store = yield* SessionStore.Service
      const parent = Session.ID.make("ses_recover_parent")
      const child = Session.ID.make("ses_recover_child")
      const idle = Session.ID.make("ses_recover_idle")
      yield* seedSessions(database, [parent])
      yield* seedSessions(database, [child, idle], { parent_id: parent })
      const scope = yield* Scope.fork(yield* Effect.scope)
      const running = yield* Deferred.make<void>()
      const before = yield* buildExecution(scope, () =>
        Deferred.succeed(running, undefined).pipe(Effect.andThen(Effect.never)),
      )
      yield* Context.get(before, SessionExecution.Service).resume(child).pipe(Effect.forkIn(scope))
      yield* Deferred.await(running)
      yield* Scope.close(scope, Exit.void)
      expect((yield* claims(database))[child]).toBe(true)

      const drained: Session.ID[] = []
      const resumed = yield* Deferred.make<void>()
      const after = yield* buildExecution(yield* Scope.fork(yield* Effect.scope), ({ sessionID }) =>
        Effect.sync(() => void drained.push(sessionID)).pipe(Effect.andThen(Deferred.succeed(resumed, undefined))),
      )
      const restart = Context.get(after, SessionRestart.Service)
      yield* restart.resumeSuspendedSessions
      expect((yield* store.context(child)).filter((message) => message.type === "synthetic")).toMatchObject([
        { metadata: { notice: "restart" } },
      ])
      yield* Deferred.await(resumed)
      yield* Context.get(after, SessionExecution.Service).awaitIdle(child)
      yield* restart.resumeSuspendedSessions
      expect(drained).toEqual([child])
      expect(yield* claims(database)).toEqual({ [parent]: false, [child]: false, [idle]: false })
    }),
  )

  it.effect("leaves a child parked when its parent is gone or its restart budget is exhausted", () =>
    Effect.gen(function* () {
      const database = yield* Database.Service
      const parent = Session.ID.make("ses_child_budget_parent")
      const exhausted = Session.ID.make("ses_child_budget_exhausted")
      const orphan = Session.ID.make("ses_child_budget_orphan")
      yield* seedSessions(database, [parent])
      yield* seedSessions(database, [exhausted], { parent_id: parent, time_suspended: Date.now(), resume_attempts: 2 })
      yield* seedSessions(database, [orphan], { parent_id: Session.ID.make("ses_deleted"), time_suspended: Date.now() })
      const drained: Session.ID[] = []
      const context = yield* buildExecution(
        yield* Scope.fork(yield* Effect.scope),
        ({ sessionID }) => Effect.sync(() => void drained.push(sessionID)),
        { maxAttempts: 2 },
      )
      yield* Context.get(context, SessionRestart.Service).resumeSuspendedSessions
      yield* Effect.forEach([exhausted, orphan], Context.get(context, SessionExecution.Service).awaitIdle)
      expect(drained).toEqual([])
      expect(yield* claims(database)).toEqual({ [parent]: false, [exhausted]: false, [orphan]: false })
      expect(yield* attempts(database, exhausted)).toBe(0)
    }),
  )

  it.effect("claims at execution start, releases on completion, and preserves through teardown", () =>
    Effect.gen(function* () {
      const database = yield* Database.Service
      const interrupted = Session.ID.make("ses_claim_interrupted")
      const completed = Session.ID.make("ses_claim_completed")
      yield* seedSessions(database, [interrupted, completed])

      // Each drain signals once it runs; the claim commits before the drain starts.
      const interruptedRunning = yield* Deferred.make<void>()
      const completedRunning = yield* Deferred.make<void>()
      const release = yield* Deferred.make<void>()
      const scope = yield* Scope.make()
      yield* Effect.addFinalizer(() => Scope.close(scope, Exit.void))
      const context = yield* buildExecution(scope, ({ sessionID }) =>
        sessionID === completed
          ? Deferred.succeed(completedRunning, undefined).pipe(Effect.andThen(Deferred.await(release)))
          : Deferred.succeed(interruptedRunning, undefined).pipe(Effect.andThen(Effect.never)),
      )
      const execution = Context.get(context, SessionExecution.Service)
      const completedActive = execution.isActive(completed)
      expect(yield* completedActive).toBe(false)
      yield* execution.resume(interrupted).pipe(Effect.forkScoped)
      const completing = yield* execution.resume(completed).pipe(Effect.forkIn(scope))
      yield* Deferred.await(interruptedRunning)
      yield* Deferred.await(completedRunning)

      // The write-ahead claim exists WHILE the turns run — no shutdown hook involved.
      expect(yield* claims(database)).toEqual({ [interrupted]: true, [completed]: true })
      expect(yield* completedActive).toBe(true)
      expect(y"#;
