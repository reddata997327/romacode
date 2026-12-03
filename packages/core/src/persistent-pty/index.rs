//! Rust counterpart of the TypeScript module `romacode/packages/core/src/persistent-pty/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { stat } from "node:fs/promises"
//   import path from "node:path"
//   import { Context, Effect, FiberSet, Layer, Schema, Stream } from "effect"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import {
//   import { Session } from "@romacode/schema/session"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { Bus } from "../bus.js"
//   import { Pty } from "@romacode/schema/pty"
//   import { Global } from "@romacode/util/global"
//   import { ShellSelect } from "../shell/select.js"
//   import {
//   import { resolveBinary } from "#persistent-pty-binary"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Options_SOURCE: &str = r#"Schema.Struct({
  handoff: Schema.optional(Handoff),
  /** Parent of per-server daemon runtime directories"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Options = String /* typeof Options.Type */; // original: type Options = typeof Options.Type
pub type Info = String /* PersistentPty.Info */; // original: type Info = PersistentPty.Info
pub type Snapshot = String /* PersistentPty.Snapshot */; // original: type Snapshot = PersistentPty.Snapshot
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Attachment {
    pub info: Info,
    pub role: Role,
    pub generation: f64,
    pub replay: String /* DaemonAttachment["replay"] */,
    pub activate: String /* () => void */,
    pub detach: String /* () => void */,
}
#[derive(Debug, Clone, Default)]
pub struct UnavailableError {
}

impl UnavailableError {
}
#[derive(Debug, Clone, Default)]
pub struct RequestError {
}

impl RequestError {
}
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct ProcessNotFoundError {
}

impl ProcessNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidCwdError {
}

impl InvalidCwdError {
}
pub type PipeInfo = String /* {
  readonly id: number
  readonly pid: number | undefined
  readonly command: readonly string[]
  readonly cwd: string
  readonly groupID: string
  readonly lifecycle:
    | { readonly status: "running" }
    | { readonly status: "exited" */; // original: type PipeInfo = {
  readonly id: number
  readonly pid: number | undefined
  readonly command: readonly string[]
  readonly cwd: string
  readonly groupID: string
  readonly lifecycle:
    | { readonly status: "running" }
    | { readonly status: "exited"
pub type PipeExit = String /* {
  readonly exitCode: number | undefined
  readonly signal: string | undefined
  /** Runs past the file's size when `outputError` is set */; // original: type PipeExit = {
  readonly exitCode: number | undefined
  readonly signal: string | undefined
  /** Runs past the file's size when `outputError` is set
pub type CreatePipeInput = String /* {
  readonly program: string
  readonly args: readonly string[]
  /** Absolute. 
  readonly cwd: string
  /** The child's whole environment */; // original: type CreatePipeInput = {
  readonly program: string
  readonly args: readonly string[]
  /** Absolute. 
  readonly cwd: string
  /** The child's whole environment
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub list: String /* (sessionID?: Session.ID) => Effect.Effect<Info[], UnavailableError> */,
    pub get: String /* (id: Pty.ID) => Effect.Effect<Info, NotFoundError | UnavailableError> */,
    pub create: String /* ( */,
    pub sessionID: String /* Session.ID, */,
    pub input: String /* { */,
    pub command: Option<String>,
    pub args: Vec<String /* readonly string */>,
    pub cwd: Option<String>,
    pub title: String,
    pub env: String /* Readonly<Record<string, string>> */,
    pub cols: Option<f64>,
    pub rows: Option<f64>,
    pub resize: String /* ( */,
    pub id: String /* Pty.ID, */,
    pub attachmentID: Option<String /* string, */>,
    pub control: String /* ( */,
    pub data: String /* Uint8Array, */,
    pub rename: String /* (id: Pty.ID, title: string | null) => Effect.Effect<Info, NotFoundError | UnavailableError> */,
    pub snapshot: String /* (id: Pty.ID) => Effect.Effect<Snapshot, NotFoundError | UnavailableError> */,
    pub read: String /* (sessionID: Session.ID, lines?: number) => Effect.Effect<ReadResult | null, UnavailableError> */,
    pub remove: String /* (id: Pty.ID) => Effect.Effect<void, NotFoundError | UnavailableError> */,
    pub shutdown: String /* () => Effect.Effect<void, UnavailableError> */,
    pub handoff: String /* () => Effect.Effect<Handoff | null, UnavailableError> */,
    pub handoffPrepared: String /* () => boolean */,
    pub attach: String /* (id: Pty.ID, input: SubscribeInput) => Effect.Effect<Attachment, NotFoundError | UnavailableError> */,
    pub createPipe: String /* (input: CreatePipeInput) => Effect.Effect<PipeInfo, UnavailableError | RequestError> */,
    pub waitPipe: String /* (id: number) => Effect.Effect<PipeExit, UnavailableError | RequestError> */,
    pub getPipe: String /* (id: number) => Effect.Effect<PipeInfo, ProcessNotFoundError | UnavailableError> */,
    pub signalPipe: String /* (id: number, signal: Signal) => Effect.Effect<void, UnavailableError | RequestError> */,
    pub setPipeMetadata: String /* (id: number, metadata: Metadata) => Effect.Effect<void, UnavailableError | RequestError> */,
    pub terminatePipe: String /* (id: number) => Effect.Effect<void, UnavailableError | RequestError> */,
    pub listPipes: String /* () => Effect.Effect<PipeInfo[], UnavailableError | RequestError> */,
    pub op: String /* "create_pty", */,
    pub program: String /* input.command ?? ShellSelect.environment(global.bin), */,
    pub group_id: String /* sessionID, */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const layer_SOURCE: &str = r#"makeLayer()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layerWith_SOURCE: &str = r#"(options: Options) => makeLayer(options)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const configured_SOURCE: &str = r#"(options?: Options) =>
  makeGlobalNode({
    service: Service,
    layer: options === undefined ? layer : makeLayer(options),
    deps: [Bus.node, Global.node],
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"configured()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"defaults to `<state>/pty`. */
  root: Schema.optional(Schema.String),
})
/** The daemon could not be reached or started; the request never ran. */
) {}

/** The daemon rejected the request, or its reply was lost after it was sent, so it may have run. */
) {}

) {}

,
) {}

) {}

/** A non-PTY process run by the daemon, its output written to `outputPath`. */
 readonly exitCode: number | undefined; readonly signal: string | undefined }
    | { readonly status: "failed"; readonly message: string }
  /** Bytes counted so far; the file can hold a little more. Pair only bytes up to here with `outputLines`. */
  readonly outputTail: number
  readonly outputLines: number
  readonly outputPath: string
  readonly outputError: string | undefined
  readonly metadata: Metadata
  readonly startedAt: number
  readonly exitedAt: number | undefined
}

 use the file's real size instead. */
  readonly finalOffset: number
  readonly outputLines: number
  readonly outputError: string | undefined
  readonly exitedAt: number
}

 the daemon's own is not inherited. */
  readonly env: Readonly<Record<string, string>>
  readonly groupID: string
  /** Absolute; truncated on open, symlinks refused. */
  readonly outputPath: string
  readonly metadata: Metadata
}

urrent one.
      const command = (id: Pty.ID, op: string, body: object) =>
        Effect.gen(function* () {
          const terminal = yield* get(id)
          const response = yield* request(daemon, { op, id: fromID(id), ...body })
          if (response.type !== "ok") return yield* unexpected(response)
          current.set(terminal.sessionID, id)
        })

      const resize = (id: Pty.ID, cols: number, rows: number, attachmentID?: string) =>
        command(id, "resize", { attachment_id: attachmentID ?? null, cols, rows })

      const control = (id: Pty.ID, attachmentID: string, cols: number, rows: number) =>
        command(id, "control", { attachment_id: attachmentID, cols, rows })

      const input = (id: Pty.ID, attachmentID: string, cols: number, rows: number, data: Uint8Array) =>
        command(id, "input", {
          attachment_id: attachmentID,
          cols,
          rows,
          data_base64: Buffer.from(data).toString("base64"),
        })

      const rename = Effect.fn("PersistentPty.rename")(function* (id: Pty.ID, title: string | null) {
        const terminal = yield* get(id)
        const response = yield* request(daemon, { op: "rename", id: fromID(id), title })
        if (response.type !== "ok") return yield* unexpected(response)
        const renamed = yield* get(id)
        yield* bus.publish(Updated, { sessionID: terminal.sessionID, terminal: renamed })
        return renamed
      })

      const snapshot = Effect.fnUntraced(function* (id: Pty.ID) {
        yield* get(id)
        const response = yield* request(daemon, { op: "snapshot", id: fromID(id) })
        if (response.type !== "snapshot") return yield* unexpected(response)
        return {
          info: toInfo(response.process),
          text: response.text,
          checkpoint: Buffer.from(response.checkpoint_base64, "base64"),
          cursor: { x: response.cursor_x, y: response.cursor_y },
        }
      })

      const read = Effect.fnUntraced(function* (sessionID: Session.ID, lines?: number) {
        if (lines !== undefined && !Schema.is(ReadLines)(lines))
          return yield* new UnavailableError({ message: "lines must be an integer between 1 and 65535" })
        const id = current.get(sessionID)
        if (!id) return null
        const terminal = yield* get(id).pipe(Effect.catchTag("PersistentPty.NotFoundError", () => Effect.succeed(null)))
        if (!terminal || terminal.sessionID !== sessionID) {
          if (current.get(sessionID) === id) current.delete(sessionID)
          return null
        }
        // Let the daemon choose the live height in the same snapshot when lines is omitted.
        const response = yield* request(daemon, { op: "read_rows", id: fromID(id), rows: lines })
        if (response.type !== "rows") return yield* unexpected(response)
        const info = toInfo(response.process)
        return {
          ptyID: info.id,
          title: info.title,
          cwd: info.cwd,
          foregroundProcess: info.foregroundProcess,
          screen: {
            text: response.lines.join("\n"),
            cols: info.size.cols,
            rows: info.size.rows,
            cursor: { x: response.cursor_x, y: response.cursor_y },
          },
        }
      })

      const remove = Effect.fn("PersistentPty.remove")(function* (id: Pty.ID) {
        const terminal = yield* get(id)
        const response = yield* request(daemon, { op: "terminate", id: fromID(id) })
        if (response.type !== "ok") return yield* unexpected(response)
        if (current.get(terminal.sessionID) === id) current.delete(terminal.sessionID)
        yield* bus.publish(Removed, { sessionID: terminal.sessionID, ptyID: id })
        return undefined
      })

      // When the prepared handoff's ticket expires; 0 when none is prepared.
      let handoffExpiresAt = 0

      const shutdown = Effect.fn("PersistentPty.shutdown")(function* () {
        handoffExpiresAt = 0
        const response = yield* daemon.shutdown.pipe(Effect.mapError(unavailable))
        current.clear()
        if (!response) return
        if (response.type !== "ok") return yield* unexpected(response)
      })

      const handoff = Effect.fn("PersistentPty.handoff")(function* () {
        const prepared = yield* daemon.handoff.pipe(Effect.mapError(unavailable))
        if (prepared) handoffExpiresAt = prepared.expiresAt
        return prepared
      })

      const removeVisibleExit = (id: Pty.ID) => {
        if (removing.has(id)) return
        removing.add(id)
        runFork(
          remove(id).pipe(
            Effect.catchTags({
              "PersistentPty.NotFoundError": () => Effect.void,
              "PersistentPty.UnavailableError": (error) =>
                Effec"#;
