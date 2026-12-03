//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-shell.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, setDefaultTimeout } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Cause, Context, Deferred, Effect, Exit, Fiber, Layer, Option, Schedule, Stream, Tracer } from "effect"
//   import { Bus } from "@romacode/core/bus"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Plugin } from "@romacode/core/plugin"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionRunCoordinator } from "@romacode/core/session/run-coordinator"
//   import { Shell } from "@romacode/core/shell"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { location } from "./fixture/location"
//   import { offlineModels } from "./fixture/models"
//   import { tmpdirScoped } from "./fixture/tmpdir"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every test boots a real Location, so shell start waits for cold plugin activation before spawning.
setDefaultTimeout(30_000)

class ExecutionControl extends Context.Service<
  ExecutionControl,
  {
    started: Deferred.Deferred<void>
    release: Deferred.Deferred<void>
    wakes: Session.ID[]
  }
>()("test/SessionShell/ExecutionControl") {}

const controlLayer = Layer.effect(
  ExecutionControl,
  Effect.gen(function* () {
    return { started: yield* Deferred.make<void>(), release: yield* Deferred.make<void>(), wakes: [] }
  }),
)

const executionLayer = Layer.effect(
  SessionExecution.Service,
  Effect.gen(function* () {
    const control = yield* ExecutionControl
    const coordinator = yield* SessionRunCoordinator.make<Session.ID, never>({
      drain: () => Deferred.succeed(control.started, undefined).pipe(Effect.andThen(Deferred.await(control.release))),
    })
    return SessionExecution.Service.of({
      active: coordinator.active,
      isActive: coordinator.isActive,
      resume: coordinator.run,
      interrupt: (sessionID) => coordinator.interrupt(sessionID),
      awaitIdle: coordinator.awaitIdle,
      wake: (sessionID) =>
        Effect.sync(() => control.wakes.push(sessionID)).pipe(Effect.andThen(coordinator.wake(sessionID))),
    })
  }),
)

const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Bus.node, Session.node, SessionExecution.node, LocationServiceMap.node]), [
    Bus.node.replace(Bus.configured({ persist: true })),
    SessionExecution.node.replace(executionLayer.pipe(Layer.provide(controlLayer))),
    offlineModels,
  ]).pipe(Layer.provideMerge(controlLayer)),
)

const setup = Effect.gen(function* () {
  const tmp = yield* tmpdirScoped()
  const session = yield* Session.Service
  const created = yield* session.create({ location: Location.Ref.make({ directory: AbsolutePath.make(tmp.path) }) })
  const locations = yield* LocationServiceMap.Service
  // Session.shell waits for plugin activation before spawning. Settle the cold activation here, under the test
  // timeout, so the 5-second waits below cover only the shell itself.
  const shell = yield* Plugin.awaitActivation.pipe(
    Effect.andThen(Shell.Service),
    Effect.provide(locations.get(created.location)),
  )
  const control = yield* ExecutionControl
  const execution = yield* SessionExecution.Service
  return { tmp, session, created, shell, control, execution }
})

const recordSpans = () => {
  const spans: Tracer.NativeSpan[] = []
  const tracer = Tracer.make({
    span(options) {
      const span = new Tracer.NativeSpan(options)
      spans.push(span)
      return span
    },
  })
  return { spans, tracer }
}

const log = (session: Session.Interface, sessionID: Session.ID, follow = false) =>
  session.log({ sessionID, follow }).pipe(Stream.filter((event) => !Bus.isSynced(event)))

// File gates prove the child process is running without relying on elapsed-time assertions.
const launch = Effect.fn(function* (fixture: Effect.Success<typeof setup>, name: string) {
  const release = Effect.promise(() => Bun.write(path.join(fixture.tmp.path, `${name}.release`), "")).pipe(
    Effect.asVoid,
  )
  yield* Effect.addFinalizer(() => release)
  const command =
    process.platform === "win32"
      ? `Write-Output '${name} started'; New-Item '${name}.started' -ItemType File | Out-Null; while (!(Test-Path '${name}.release') -and (Test-Path $PWD)) { Start-Sleep -Milliseconds 10 }; Write-Output '${name} finished'`
      : `printf '${name} started\\n'; touch ${name}.started; while [ ! -f ${name}.release ] && [ -d "$PWD" ]; do sleep 0.01; done; printf '${name} finished\\n'`
  const caller = yield* fixture.session
    .shell({ sessionID: fixture.created.id, command })
    .pipe(Effect.scoped, Effect.forkScoped)
  yield* Effect.promise(() => Bun.file(path.join(fixture.tmp.path, `${name}.started`)).exists()).pipe(
    Effect.repeat({ until: (exists) => exists, schedule: Schedule.spaced("10 millis") }),
    Effect.timeout("5 seconds"),
  )
  const event = yield* log(fixture.session, fixture.created.id, true).pipe(
    Stream.filter((event): event is SessionEvent.Shell.Started => event.type === "session.shell.started"),
    Stream.filter((event) => event.data.shell.command === command),
    Stream.runHead,
    Effect.map(Option.getOrThrow),
    Effect.timeout("5 seconds"),
  )
  return { caller, shellID: event.data.shell.id, release }
})

describe("Session.shell", () => {
  it.live("runs shells concurrently with an active model and waits for each shell's own completion", () =>
    Effect.gen(function* () {
      const fixture = yield* setup
      const model = yield* fixture.execution.resume(fixture.created.id).pipe(Effect.forkScoped)
      yield* Deferred.await(fixture.control.started).pipe(Effect.timeout("5 seconds"))
      const first = yield* launch(fixture, "first")
      const second = yield* launch(fixture, "second")

      expect(yield* fixture.execution.active).toContain(fixture.created.id)
      expect(first.caller.pollUnsafe()).toBeUndefined()
      expect(second.caller.pollUnsafe()).toBeUndefined()
      expect(yield* fixture.session.messages({ sessionID: fixture.created.id, order: "asc" })).toMatchObject([
        { type: "shell", shellID: first.shellID, status: "running", metadata: { background: true } },
        { type: "shell", shellID: second.shellID, status: "running", metadata: { background: true } },
      ])

      yield* second.release
      yield* Fiber.join(second.caller).pipe(Effect.timeout("5 seconds"))
      expect(first.caller.pollUnsafe()).toBeUndefined()
      expect(yield* fixture.session.inbox(fixture.created.id)).toMatchObject([
        {
          type: "synthetic",
          payload: {
            metadata: { source: "shell", shellID: second.shellID, state: "completed" },
            text: expect.stringContaining("second finished"),
          },
        },
      ])
      yield* first.release
      yield* Fiber.join(first.caller).pipe(Effect.timeout("5 seconds"))
      "#;
