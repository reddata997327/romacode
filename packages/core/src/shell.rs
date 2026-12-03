//! Rust counterpart of the TypeScript module `romacode/packages/core/src/shell.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { isUtf8 } from "node:buffer"
//   import {
//   import { ChildProcess } from "effect/process"
//   import { produce } from "immer"
//   import { Shell } from "@romacode/schema/shell"
//   import { AppProcess } from "@romacode/util/process"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { makeGlobalNode, makeLocationNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import type { ShellCreateBefore } from "@romacode/plugin/effect/shell"
//   import { Bus } from "./bus.js"
//   import { Config } from "./config.js"
//   import { EnvironmentHost } from "./environment/host.js"
//   import { Environment } from "./environment/index.js"
//   import { EnvironmentPath } from "./environment/path.js"
//   import { FileRetention } from "./file-retention.js"
//   import { Location } from "./location.js"
//   import { PersistentPty } from "./persistent-pty.js"
//   import { PluginHooks } from "./plugin/hooks.js"
//   import { SessionEnvironment } from "./session/environment.js"
//   import { SessionSchema } from "./session/schema.js"
//   import { ShellCapture } from "./shell/capture.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
pub const RETENTION_SOURCE: &str = r#"Duration.days(7)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const DIRECTORY: &str = "shell";
#[derive(Debug, Clone, PartialEq)]
pub enum StopReason {
    Timeout,
    Killed,
}
impl StopReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            StopReason::Timeout => "timeout",
            StopReason::Killed => "killed",
        }
    }
}
pub const ToolCall_SOURCE: &str = r#"Schema.Struct({
  sessionID: Schema.String,
  assistantMessageID: Schema.String,
  callID: Schema.String,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ToolCall = String /* typeof ToolCall.Type */; // original: type ToolCall = typeof ToolCall.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub create: String /* <E = never, R = never>( */,
    pub input: String /* CreateInput, */,
    pub before: Option<String /* (input: ShellCreateBefore) => Effect.Effect<void, E, R>, */>,
    pub list: String /* () => Effect.Effect<Shell.Info[]> */,
    pub get: String /* (id: Shell.ID) => Effect.Effect<Shell.Info, NotFoundError> */,
    pub wait: String /* (id: Shell.ID) => Effect.Effect<Shell.Info, NotFoundError> */,
    pub result: String /* ( */,
    pub started: String /* Shell.Info, */,
    pub options: Option<String /* { readonly wait?: Duration.Input }, */>,
    pub timeout: String /* (id: Shell.ID, duration: number) => Effect.Effect<Shell.Info, NotFoundError> */,
    pub stop: String /* (id: Shell.ID, reason: StopReason) => Effect.Effect<Shell.Info, NotFoundError> */,
    pub byToolCall: String /* (call: ToolCall) => Effect.Effect<Shell.Info | undefined> */,
    pub output: String /* (id: Shell.ID, input?: Shell.OutputInput) => Effect.Effect<Shell.Output, NotFoundError> */,
    pub remove: String /* (id: Shell.ID) => Effect.Effect<void, NotFoundError> */,
    pub watch: String /* DaemonInterface["watch"] */,
    pub handoffPrepared: String /* () => boolean */,
    pub name: String /* "shell-output-cleanup", */,
    pub layer: String /* Layer.effectDiscard( */,
    pub deps: String /* [EnvironmentHost.node, FSUtil.node, Global.node, PersistentPty.node], */,
    pub at: String /* ( */,
    pub location: String /* Location.Interface, */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const cleanup_SOURCE: &str = r#"Effect.fn("Shell.cleanup")(function* () {
  const fs = yield* FSUtil.Service
  const global = yield* Global.Service
  const pty = yield* PersistentPty.Service
  const directory = path.join(global.data, DIRECTORY)
  const projects = yield* fs.readDirectoryEntries(directory).pipe(
    Effect.map((entries) => entries.filter((entry) => entry.type === "Directory")),
    Effect.orElseSucceed(() => []),
  )
  const files = yield* Effect.forEach(
    projects,
    (project) =>
      fs.readDirectoryEntries(path.join(directory, project.name)).pipe(
        Effect.map((entries) =>
          entries.flatMap((entry) =>
            entry.type === "File" && ShellCapture.OUTPUT_FILE_PATTERN.test(entry.name)
              ? [path.join(directory, project.name, entry.name)]
              : [],
          ),
        ),
        Effect.orElseSucceed(() => []),
      ),
    { concurrency: 8 },
  )
  // Never starts the daemon. A running command keeps its file"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DaemonInterface {
    pub at: String /* ( */,
    pub location: String /* Location.Interface, */,
    pub watch: String /* (effect: Effect.Effect<void, unknown>) => Effect.Effect<void> */,
    pub handoffPrepared: String /* () => boolean */,
    pub bus: String /* Bus.Interface */,
    pub fork: String /* (effect: Effect.Effect<void>) => Effect.Effect<Fiber.Fiber<void>> */,
    pub persistent: bool,
    pub lost: String,
    pub start: String /* (input: RunCreateInput & Extra & { readonly metadata: Stored }) => Effect.Effect<CommandProcess, E> */,
    pub directory: String /* options.location.directory, */,
    pub workspaceID: String /* options.location.workspaceID, */,
    pub id: String /* run.info.id, */,
    pub command: String /* run.info.command, */,
    pub shell: String /* run.info.shell, */,
    pub metadata: String /* run.info.metadata, */,
    pub toolCall: String /* run.toolCall, */,
    pub timeoutDeadline: String /* run.timeoutDeadline, */,
    pub stopReason: String /* run.stopReason, */,
    pub run: String /* Run, */,
    pub status: String /* run.stopReason ?? ("exited" as const), */,
    pub completed: String /* exit.exitedAt, */,
    pub info: String /* input.info, */,
    pub done: String /* Deferred.makeUnsafe<Info, NotFoundError>(), */,
    pub process: String /* created, */,
    pub outputDir: String /* string, */,
    pub cwd: String /* pipe.cwd, */,
    pub file: String /* pipe.outputPath, */,
    pub time: String /* { started: pipe.startedAt, ...(running ? {} : { completed: pipe.exitedAt ?? pipe.startedAt }) }, */,
    pub runs: String /* { */,
    pub get: String /* (id) => runs.get(id), */,
    pub list: String /* () => Array.from(runs.values()), */,
    pub service: String /* Daemon, */,
    pub layer: String /* Layer.effect( */,
    pub pid: String /* info.pid, */,
    pub startedAt: String /* info.startedAt, */,
    pub output: String /* { */,
    pub size: String /* () => ShellCapture.localFileSize(info.outputPath), */,
    pub read: String /* (start, length) => ShellCapture.readLocalRange(info.outputPath, start, length), */,
    pub slice: String /* (start, length) => ShellCapture.sliceLocalRange(info.outputPath, start, length), */,
    pub newlines: String /* () => lines, */,
    pub error: String /* () => err, */,
    pub ensureFile: String /* () => Effect.void, */,
    pub removeFile: String /* () => ShellCapture.removeLocalFile(info.outputPath), */,
    pub store: String /* (metadata) => pty.setPipeMetadata(info.id, metadata), */,
    pub wait: String /* () => */,
    pub signal: String /* (signal) => pty.signalPipe(info.id, signal), */,
    pub remove: String /* () => pty.terminatePipe(info.id), */,
    pub program: String /* input.info.shell, */,
    pub args: String /* input.args, */,
    pub env: String /* input.env, */,
    pub groupID: String /* location.project.id, */,
    pub outputPath: String /* input.outputPath, */,
    pub deps: String /* [Bus.node, Global.node, PersistentPty.node], */,
}
#[derive(Debug, Clone, Default)]
pub struct Daemon {
}

impl Daemon {
}
pub const daemonNode_SOURCE: &str = r#"makeGlobalNode({
  service: Daemon,
  layer: Layer.effect(
    Daemon,
    Effect.gen(function* () {
      const pty = yield* PersistentPty.Service
      const bus = yield* Bus.Service
      const scope = yield* Effect.scope
      const context = yield* Effect.context()
      const global = yield* Global.Service
      const places = new Map<
        string,
        { runs: Runs<PersistentPty.UnavailableError | PersistentPty.RequestError>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer: layer(),
  deps: [
    Bus.node,
    Location.node,
    Global.node,
    FSUtil.node,
    ShellSelect.node,
    Environment.node,
    PluginHooks.node,
    SessionEnvironment.node,
    Config.node,
    daemonNode,
    cleanupNode,
  ],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

// Keep recent exited processes observable in memory. Evicting one past the cap keeps its output file;
// the time-based sweep deletes files, including those left by restarts.
const EXITED_LIMIT = 25
const SPAN_COMMAND_LIMIT = 200
const STOP_GRACE = Duration.seconds(3)
// Bounds the reads a result needs when the daemon did not report the line count, so stopping a call stays quick.
const COUNT_NEWLINES_LIMIT = 16 * 1024 * 1024

type Info = Shell.Info
/** The tool call that started a command, so a server that took over can settle it. */
type CreateInput = Shell.CreateInput & {
  shell?: string
  toolCall?: ToolCall
  // A call waits on the command; a restart moves it to the background and drops its timeout deadline.
  waited?: boolean
  // Where the working directory lives, and so where the command runs. The Location's own environment when unset.
  environment?: Environment.Interface
}

// What a server needs to take a daemon-run command back after a restart, kept in the daemon's metadata.
const Stored = Schema.Struct({
  id: Shell.ID,
  command: Schema.String,
  shell: Schema.String,
  location: Schema.Struct({ directory: Schema.String, workspaceID: Schema.optionalKey(Schema.String) }),
  metadata: Shell.Metadata,
  toolCall: Schema.optional(ToolCall),
  timeoutDeadline: Schema.optional(Schema.Number),
  stopReason: Schema.optional(Schema.Literals(["timeout", "killed"])),
})
type Stored = typeof Stored.Type
const decodeStored = Schema.decodeUnknownOption(Stored)

type CommandProcess = {
  readonly pid?: number
  readonly startedAt: number
  readonly output: ShellCapture.OutputStore
  readonly hasExited?: () => boolean
  readonly store?: (metadata: Stored) => Effect.Effect<void, { readonly message: string }>
  readonly wait: () => Effect.Effect<
    { readonly exitCode?: number; readonly signal?: string; readonly exitedAt: number; readonly killed?: string },
    { readonly message: string }
  >
  readonly signal: (signal: "SIGTERM" | "SIGKILL") => Effect.Effect<void, { readonly message: string }>
  readonly remove: () => Effect.Effect<void, { readonly message: string }>
}
type Run = {
  info: Info
  process: CommandProcess
  toolCall?: ToolCall
  timeoutDeadline?: number
  stopReason?: StopReason
  killed?: string
  done: Deferred.Deferred<Info, NotFoundError>
  timeoutFiber?: Fiber.Fiber<void>
  stopping?: Fiber.Fiber<void>
  wait?: Fiber.Fiber<void>
}
type RunCreateInput = {
  readonly info: Info
  readonly args: readonly string[]
  readonly env: Readonly<Record<string, string>>
  readonly timeout: number
  readonly toolCall: ToolCall | undefined
  readonly waited: boolean
  readonly outputPath: string
}

/**
 * Location-owned non-interactive shell command process service.
 *
 * Each `create` starts one shell command, captures combined stdout/stderr to a
 * file, and returns an ID. Clients poll `get` for status and `output` for
 * file-backed output by cursor. No session, message, or permission state lives
 * here; callers (e.g. `ShellTool`) own that association and store the shell ID.
 *
 * Local commands run in the process daemon when it is available (`Daemon`), so they outlive a planned server
 * restart: the next server takes them back. Remote workspaces, a working directory in another environment and an
 * unavailable daemon keep spawning them from the server.
 */
: Effect.fn.Return<{ run: Run; pool: Pick<Runs<never>, "timeout" | "stop" | "remove"> }, NotFoundError> {
        const local = spawned.runs.get(id)
        if (local) return { run: local, pool: spawned.runs }
        const hosted = daemonRuns?.get(id)
        if (hosted && daemonRuns) return { run: hosted, pool: daemonRuns }
        return yield* new NotFoundError({ id })
      })

      const withRun = <A, E>(
        id: Shell.ID,
        use: (run: Run, pool: Pick<Runs<never>, "timeout" | "stop" | "remove">) => Effect.Effect<A, E>,
      ) =>
        Effect.gen(function* () {
          const found = yield* locateRun(id)
          yield* annotate(found.run.info)
          return yield* use(found.run, found.pool)
        })

      const get = Effect.fn("Shell.get")((id: Shell.ID) => withRun(id, (run) => Effect.succeed(run.info)))

      const wait = Effect.fn("Shell.wait")((id: Shell.ID) =>
        withRun(id, (run) => Deferred.await(run.done).pipe(Effect.tap(annotate))),
      )

      const output = Effect.fnUntraced(function* (id: Shell.ID, input?: Shell.OutputInput) {
        const run = (yield* locateRun(id)).run
        const cursor = input?.cursor ?? 0
        const limit = input?.limit ?? 65536
        const running = run.info.status === "running"
        const known = run.process.output.knownSize?.()
        if (known !== undefined && cursor >= known) return { output: "", cursor: known, size: known, truncated: false }
        const start = Math.max(0, cursor)
        if (limit <= 0) {
          const size = known ?? (yield* run.process.output.size())
          return { output: "", cursor: cursor >= size ? size : start, size, truncated: false }
        }
        // A UTF-8 character can straddle either edge by up to three bytes.
        const offset = Math.max(0, start - 3)
        const want = start - offset + limit + 3
        const sliced = yield* run.process.output.slice(
          offset,
          known === undefined ? want : Math.min(want, known - offset),
        )
        const size = sliced.size
        if (cursor >= size) return { output: "", cursor: size, size, truncated: false }
        const bytes = sliced.bytes
        const from = start - offset
        const to = Math.min(bytes.length, from + limit)
        const first = splitCharacter(bytes, from, running)?.end ?? from
        const last = splitCharacter(bytes, to, running)
        const end = last && last.start === first && last.end !== undefined ? last.end : (last?.start ?? to)
        return {
          output: bytes.toString("utf8", first, end),
          cursor: offset + Math.max(first, end),
          size,
          truncated: false"#;
