//! Rust counterpart of the TypeScript module `romacode/packages/core/src/pty.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import type { Disp, Proc } from "#pty"
//   import { Context, Effect, Layer, Schema, Types } from "effect"
//   import { Pty } from "@romacode/schema/pty"
//   import { Bus } from "./bus.js"
//   import { EnvironmentHost } from "./environment/host.js"
//   import { Environment } from "./environment/index.js"
//   import { Location } from "./location.js"
//   import { ShellSelect } from "./shell/select.js"
//   import { lazy } from "./util/lazy.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Pty.ID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* Pty.ID */; // original: type ID = Pty.ID
pub const Info_SOURCE: &str = r#"Pty.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* Types.DeepMutable<typeof Info.Type> */; // original: type Info = Types.DeepMutable<typeof Info.Type>
pub const CreateInput_SOURCE: &str = r#"Pty.CreateInput"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CreateInput = String /* typeof CreateInput.Type */; // original: type CreateInput = typeof CreateInput.Type
pub const UpdateInput_SOURCE: &str = r#"Pty.UpdateInput"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type UpdateInput = String /* typeof UpdateInput.Type */; // original: type UpdateInput = typeof UpdateInput.Type
pub type AttachInput = String /* {
  // Absolute output cursor to replay from. -1 tails from the current end */; // original: type AttachInput = {
  // Absolute output cursor to replay from. -1 tails from the current end
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Attachment {
    pub replay: String,
    pub cursor: f64,
    pub write: String /* (data: string) => void */,
    pub activate: String /* () => void */,
    pub detach: String /* () => void */,
}
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct ExitedError {
}

impl ExitedError {
}
#[derive(Debug, Clone, Default)]
pub struct UnavailableError {
}

impl UnavailableError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub list: String /* () => Effect.Effect<Info[]> */,
    pub get: String /* (id: ID) => Effect.Effect<Info, NotFoundError> */,
    pub create: String /* (input: CreateInput) => Effect.Effect<Info, UnavailableError> */,
    pub update: String /* (id: ID, input: UpdateInput) => Effect.Effect<Info, NotFoundError> */,
    pub remove: String /* (id: ID) => Effect.Effect<void, NotFoundError> */,
    pub write: String /* (id: ID, data: string) => Effect.Effect<void, NotFoundError> */,
    pub attach: String /* (id: ID, input: AttachInput) => Effect.Effect<Attachment, NotFoundError | ExitedError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Bus.node, Environment.node, EnvironmentHost.node, Location.node, ShellSelect.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const BUFFER_LIMIT = 1024 * 1024 * 2
// Exited sessions stay observable (status, exit code, retained output) until removed explicitly.
// Cap retention so abandoned terminals do not accumulate unbounded buffers.
const EXITED_LIMIT = 25
const pty = lazy(() => import("#pty"))

type Subscriber = {
  readonly onData: (chunk: string) => void
  readonly onEnd: (event: { exitCode?: number }) => void
  active: boolean
  detached: boolean
  pending: string[]
  end?: { exitCode?: number }
}

type Active = {
  info: Info
  process: Proc
  // Retained output ending at cursor.
  buffer: string
  cursor: number
  subscribers: Map<object, Subscriber>
  listeners: Disp[]
}

 omitted replays the full retained buffer.
  readonly cursor?: number
  // Callbacks fire synchronously from the native PTY data path; keep them non-blocking.
  readonly onData: (chunk: string) => void
  // Fired once when the session stops producing output: process exit (exitCode set), removal, or service teardown.
  readonly onEnd: (event: { exitCode?: number }) => void
}

) {}

) {}

/** The runtime cannot host pseudo-terminals, which need a local host process. */
) {}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    const environment = yield* Environment.Service
    const host = yield* EnvironmentHost.Service
    const location = yield* Location.Service
    const shell = yield* ShellSelect.Service
    const context = yield* Effect.context()
    const runFork = Effect.runForkWith(context)
    const sessions = new Map<ID, Active>()
    const exitOrder: ID[] = []

    function notifyEnd(session: Active, event: { exitCode?: number }) {
      for (const subscriber of session.subscribers.values()) {
        if (!subscriber.active) {
          subscriber.end = event
          continue
        }
        try {
          subscriber.onEnd(event)
        } catch {}
      }
      session.subscribers.clear()
    }

    function teardown(session: Active) {
      for (const listener of session.listeners) listener.dispose()
      session.listeners.length = 0
      if (session.info.status === "running") {
        try {
          session.process.kill()
        } catch {}
      }
      notifyEnd(session, {})
    }

    yield* Effect.addFinalizer(() =>
      Effect.sync(() => {
        for (const session of sessions.values()) teardown(session)
        sessions.clear()
        exitOrder.length = 0
      }),
    )

    const requireSession = Effect.fn("Pty.requireSession")(function* (id: ID) {
      const session = sessions.get(id)
      if (!session) return yield* new NotFoundError({ ptyID: id })
      return session
    })

    const removeSession = Effect.fnUntraced(function* (id: ID) {
      const session = sessions.get(id)
      if (!session) return
      sessions.delete(id)
      const index = exitOrder.indexOf(id)
      if (index !== -1) exitOrder.splice(index, 1)
      yield* Effect.logInfo("removing session", { id })
      teardown(session)
      yield* bus.publish(Pty.Event.Deleted, { id: session.info.id })
    })

    const remove = Effect.fn("Pty.remove")(function* (id: ID) {
      yield* requireSession(id)
      yield* removeSession(id)
    })

    const list = Effect.fn("Pty.list")(function* () {
      return Array.from(sessions.values()).map((session) => session.info)
    })

    const get = Effect.fn("Pty.get")(function* (id: ID) {
      return (yield* requireSession(id)).info
    })

    const create = Effect.fn("Pty.create")(function* (input: CreateInput) {
      if (!host.available)
        return yield* new UnavailableError({ message: "PTY sessions are not available in this runtime" })
      if (!environment.local)
        return yield* new UnavailableError({ message: "PTY sessions are not available for this location" })
      const id = ID.ascending()
      const command = input.command || (yield* shell.resolve({ priority: "config" }))
      const args = ShellSelect.login(command) ? [...(input.args ?? []), "-l"] : [...(input.args ?? [])]
      const cwd = input.cwd || location.directory
      const env = {
        ...process.env,
        ...input.env,
        TERM: "xterm-256color",
        ROMACODE_TERMINAL: "1",
      } as Record<string, string>
      if (process.platform === "win32") {
        env.LC_ALL = "C.UTF-8"
        env.LC_CTYPE = "C.UTF-8"
        env.LANG = "C.UTF-8"
      }
      yield* Effect.logInfo("creating session", { id, cmd: command, args, cwd })
      const { spawn } = yield* Effect.promise(() => pty())
      const proc = yield* Effect.sync(() => spawn(command, args, { name: "xterm-256color", cwd, env }))
      const info: Info = {
        id,
        title: input.title || `Terminal ${id.slice(-4)}`,
        command,
        args,
        cwd,
        status: "running",
        pid: proc.pid,
      }
      const session: Active = {
        info,
        process: proc,
        buffer: "",
        cursor: 0,
        subscribers: new Map(),
        listeners: [],
      }
      sessions.set(id, session)
      session.listeners.push(
        proc.onData((chunk) => {
          session.cursor += chunk.length
          for (const [token, subscriber] of session.subscribers.entries()) {
            if (!subscriber.active) {
              subscriber.pending.push(chunk)
              continue
            }
            try {
              subscriber.onData(chunk)
            } catch {
              session.subscribers.delete(token)
            }
          }
          session.buffer += chunk
          if (session.buffer.length <= BUFFER_LIMIT) return
          session.buffer = session.buffer.slice(session.buffer.length - BUFFER_LIMIT)
        }),
        proc.onExit(({ exitCode }) => {
          if (session.info.status === "exited") return
          session.info.status = "exited"
          session.info.exitCode = exitCode
          notifyEnd(session, { exitCode })
          exitOrder.push(id)
          runFork(
            Effect.gen(function* () {
              "#;
