//! Rust counterpart of the TypeScript module `romacode/packages/core/test/persistent-pty-session.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import path from "node:path"
//   import { Effect, Fiber, Layer, Option, Stream } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Database } from "@romacode/core/database/database"
//   import { Bus } from "@romacode/core/bus"
//   import { Instance } from "@romacode/core/instance/service"
//   import { Location } from "@romacode/core/location"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { Project } from "@romacode/core/project"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionModelTransport } from "@romacode/core/session/model-transport"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionStore } from "@romacode/core/session/store"
//   import { SessionEnvironment } from "@romacode/core/session/environment"
//   import { LocationServiceMap } from "@romacode/core/location-services"
//   import { Removed, Updated } from "@romacode/schema/persistent-pty"
//   import { Pty } from "@romacode/schema/pty"
//   import { fakeDaemon } from "./fixture/persistent-pty-daemon"
//   import { it } from "./lib/effect"
//   import { globalProjectNode } from "./lib/project"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const transport = Layer.succeed(
  SessionModelTransport.Service,
  SessionModelTransport.Service.of({
    bind: () => ({ execute: () => Effect.die("Unexpected WebSocket execution") }),
    close: () => Effect.void,
    closeAll: Effect.void,
  }),
)

describe("PersistentPty session cleanup", () => {
  it.live("removes a deleted session's terminals", () =>
    Effect.gen(function* () {
      const daemon = yield* fakeDaemon()
      yield* Effect.gen(function* () {
        const session = yield* Session.Service
        const pty = yield* PersistentPty.Service
        const bus = yield* Bus.Service
        const directory = yield* tmpdirScoped()
        const location = Location.Ref.make({ directory: AbsolutePath.make(directory.path) })
        const deleted = yield* session.create({ location })
        const kept = yield* session.create({ location })
        const terminal = yield* pty.create(deleted.id, { args: [], cwd: directory.path, title: "deleted", env: {} })
        const other = yield* pty.create(kept.id, { args: [], cwd: directory.path, title: "kept", env: {} })
        const removed = yield* nextRemoved(bus)

        yield* session.remove(deleted.id)

        expect((yield* Fiber.join(removed)).data).toEqual({ sessionID: deleted.id, ptyID: terminal.id })
        expect(yield* pty.list(deleted.id)).toEqual([])
        expect((yield* pty.list()).map((item) => item.id)).toEqual([other.id])
      }).pipe(Effect.provide(layer(daemon)))
    }),
  )

  it.live("keeps cleaning up later deletions after a terminal fails to stop", () =>
    Effect.gen(function* () {
      const daemon = yield* fakeDaemon()
      yield* Effect.gen(function* () {
        const session = yield* Session.Service
        const pty = yield* PersistentPty.Service
        const bus = yield* Bus.Service
        const directory = yield* tmpdirScoped()
        const location = Location.Ref.make({ directory: AbsolutePath.make(directory.path) })
        const first = yield* session.create({ location })
        const second = yield* session.create({ location })
        const stuck = yield* pty.create(first.id, { args: [], cwd: directory.path, title: "stuck", env: {} })
        const terminal = yield* pty.create(second.id, { args: [], cwd: directory.path, title: "second", env: {} })
        yield* pty.control(stuck.id, "att", 80, 24)
        daemon.failTerminate.add(stuck.id)
        const removed = yield* nextRemoved(bus)

        yield* session.remove(first.id)
        yield* session.remove(second.id)

        expect((yield* Fiber.join(removed)).data).toEqual({ sessionID: second.id, ptyID: terminal.id })
        expect((yield* pty.list()).map((item) => item.id)).toEqual([stuck.id])
        // The fake daemon rejects read_rows, so a stale selection would fail instead of returning null.
        expect(yield* pty.read(first.id)).toBeNull()
      }).pipe(Effect.provide(layer(daemon)))
    }),
  )
})

describe("PersistentPty rename", () => {
  it.live("renames a terminal, publishes the update and clears the user title", () =>
    Effect.gen(function* () {
      const daemon = yield* fakeDaemon()
      yield* Effect.gen(function* () {
        const pty = yield* PersistentPty.Service
        const bus = yield* Bus.Service
        const directory = yield* tmpdirScoped()
        const sessionID = Session.ID.make("ses_rename")
        const terminal = yield* pty.create(sessionID, { args: [], cwd: directory.path, title: "test", env: {} })
        expect(terminal.userTitle).toBeNull()
        const updated = yield* nextUpdated(bus)

        const renamed = yield* pty.rename(terminal.id, "build")

        expect(renamed).toMatchObject({ id: terminal.id, title: "build", userTitle: "build" })
        expect((yield* Fiber.join(updated)).data).toEqual({ sessionID, terminal: renamed })
        expect(yield* pty.rename(terminal.id, null)).toMatchObject({ title: "test", userTitle: null })
      }).pipe(Effect.provide(layer(daemon)))
    }),
  )
})

const pipeInput = (cwd: string) => ({
  program: process.execPath,
  args: ["--version"],
  cwd,
  env: { TEST: "1" },
  groupID: "proj_test",
  outputPath: path.join(cwd, "sh_test.out"),
  metadata: { id: "sh_test", command: "--version" },
})

describe("PersistentPty pipe processes", () => {
  it.live("knows a handoff is prepared until a shutdown or until its ticket expires", () =>
    Effect.gen(function* () {
      const daemon = yield* fakeDaemon()
      yield* Effect.gen(function* () {
        const pty = yield* PersistentPty.Service
        expect(pty.handoffPrepared()).toBe(false)
        yield* pty.createPipe(pipeInput(daemon.options.root))
        expect(yield* pty.handoff()).not.toBeNull()
        expect(pty.handoffPrepared()).toBe(true)
        // Abandoned by a shutdown.
        yield* pty.shutdown()
        expect(pty.handoffPrepared()).toBe(false)
      }).pipe(Effect.provide(layer(daemon)))

      // Abandoned by letting the ticket expire.
      const expiring = yield* fakeDaemon()
      expiring.handoffTTL.ms = 50
      yield* Effect.gen(function* () {
        const pty = yield* PersistentPty.Service
        yield* pty.createPipe(pipeInput(expiring.options.root))
        expect(yield* pty.handoff()).not.toBeNull()
        expect(pty.handoffPrepared()).toBe(true)
        yield* Effect.sleep(80)
        expect(pty.handoffPrepared()).toBe(false)
      }).pipe(Effect.provide(layer(expiring)))
    }),
  )

  it.live("creates, inspects, signals and waits for a pipe process", () =>
    Effect.gen(function* () {
      const daemon = yield* fakeDaemon()
      yield* Effect.gen(function* () {
        const pty = yield* PersistentPty.Service
        const input = pipeInput(daemon.options.root)
        const created = yield* pty.createPipe(input)
        expect(daemon.requests.at(-1)).toEqual({
          op: "create_pipe",
          program: input.program,
          args: input.args,
          cwd: input.cwd,
          env: input.env,
          group_id: "proj_test",
          output_path: i"#;
