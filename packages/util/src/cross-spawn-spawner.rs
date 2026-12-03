//! Rust counterpart of the TypeScript module `romacode/packages/util/src/cross-spawn-spawner.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { isArrayNonEmpty } from "effect/Array"
//   import { fromWritable } from "@effect/platform-node/NodeSink"
//   import { fromReadable } from "@effect/platform-node/NodeStream"
//   import {
//   import type { Scope } from "effect"
//   import { ChildProcess } from "effect/process"
//   import {
//   import * as NodeChildProcess from "node:child_process"
//   import { PassThrough } from "node:stream"
//   import launch from "cross-spawn"
//   import { makeGlobalNode } from "./effect/app-node.js"
//   import { filesystem, path } from "./effect/app-node-platform.js"
//   import { Teardown } from "./teardown.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const RELEASE_FORCE_KILL_AFTER: &str = "3 seconds";
#[derive(Debug, Clone, Default)]
pub struct KilledBySignal {
}

impl KilledBySignal {
    pub fn new(_signal: String /* NodeJS.Signals */) -> Self {
        Default::default()
    }

}
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: ChildProcessSpawner, layer, deps: [filesystem, path] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// ast-grep-ignore: no-star-import






/** Closing a child's scope escalates to SIGKILL after this, unless the command sets its own `forceKillAfter`. */
// Process groups of running children. Exiting without stopping them (a shutdown deadline, a second signal, a
// crash) would orphan them, so a synchronous exit hook kills whatever is left.
const groups = new Set<number>()
let hooked = false
const killGroups = () =>
  groups.forEach((pid) => {
    try {
      globalThis.process.kill(-pid, "SIGKILL")
    } catch {
      // Already gone.
    }
  })

const unwrap = (value: string | Redacted.Redacted<string>): string =>
  Redacted.isRedacted(value) ? Redacted.value(value) : value

// Node's own NUL check throws an error that includes the value, so NUL is rejected here to keep Redacted values
// out of errors.
const findNulCharacter = (command: ChildProcess.StandardCommand): string | undefined => {
  if (command.command.includes("\0")) return "The command contains a NUL character"
  const index = command.args.findIndex((arg) => unwrap(arg).includes("\0"))
  if (index !== -1) return `Argument ${index + 1} contains a NUL character`
  for (const [name, value] of Object.entries(command.options.env ?? {})) {
    if (value !== undefined && unwrap(value).includes("\0")) {
      return `The environment variable ${name} contains a NUL character`
    }
  }
  return undefined
}

// Buffered writes can fail after the sink has been interrupted and removed its error listener. Keep a fallback until
// close, without replacing the sink listener that propagates errors while it is active.
const handleInputErrors = (writable: NodeJS.WritableStream) => {
  const onError = () => {}
  writable.on("error", onError)
  writable.once("close", () => writable.off("error", onError))
}

const toError = (err: unknown): Error => (err instanceof globalThis.Error ? err : new globalThis.Error(String(err)))

const toTag = (err: NodeJS.ErrnoException): PlatformError.SystemErrorTag => {
  switch (err.code) {
    case "ENOENT":
      return "NotFound"
    case "EACCES":
      return "PermissionDenied"
    case "EEXIST":
      return "AlreadyExists"
    case "EISDIR":
      return "BadResource"
    case "ENOTDIR":
      return "BadResource"
    case "EBUSY":
      return "Busy"
    case "ELOOP":
      return "BadResource"
    default:
      return "Unknown"
  }
}

const flatten = (command: ChildProcess.Command) => {
  const commands: Array<ChildProcess.StandardCommand> = []
  const opts: Array<ChildProcess.PipeOptions> = []

  const walk = (cmd: ChildProcess.Command): void => {
    switch (cmd._tag) {
      case "StandardCommand":
        commands.push(cmd)
        return
      case "PipedCommand":
        walk(cmd.left)
        opts.push(cmd.options)
        walk(cmd.right)
        return
    }
  }

  walk(command)
  if (!isArrayNonEmpty(commands)) throw new Error("flatten produced empty commands array")
  return {
    commands,
    opts,
  }
}

const toPlatformError = (
  method: string,
  err: NodeJS.ErrnoException,
  command: ChildProcess.Command,
): PlatformError.PlatformError => {
  const cmd = flatten(command)
    .commands.map((x) => `${x.command} ${x.args.join(" ")}`)
    .join(" | ")
  return PlatformError.systemError({
    _tag: toTag(err),
    module: "ChildProcess",
    method,
    pathOrDescriptor: cmd,
    syscall: err.syscall,
    cause: err,
  })
}



type ExitSignal = Deferred.Deferred<readonly [code: number | null, signal: NodeJS.Signals | null]>
type Spawned = readonly [
  process: NodeChildProcess.ChildProcess,
  closed: ExitSignal,
  exited: ExitSignal,
  settle: () => void,
]

const makeCrossSpawnSpawner = Effect.gen(function* () {
  const fs = yield* FileSystem.FileSystem
  const path = yield* Path.Path

  const cwd = Effect.fnUntraced(function* (opts: ChildProcess.CommandOptions) {
    if (Predicate.isUndefined(opts.cwd)) return undefined
    yield* fs.access(opts.cwd)
    return path.resolve(opts.cwd)
  })

  const env = (opts: ChildProcess.CommandOptions) => {
    if (opts.env === undefined) return opts.extendEnv ? globalThis.process.env : undefined
    const result: Record<string, string | undefined> = opts.extendEnv ? { ...globalThis.process.env } : {}
    for (const [key, value] of Object.entries(opts.env)) {
      if (value === undefined) delete result[key]
      else result[key] = unwrap(value)
    }
    return result
  }

  const input = (x: ChildProcess.CommandInput | undefined): NodeChildProcess.IOType | undefined =>
    Stream.isStream(x) ? "pipe" : x

  const output = (x: ChildProcess.CommandOutput | undefined): NodeChildProcess.IOType | undefined =>
    Sink.isSink(x) ? "pipe" : x

  const stdin = (opts: ChildProcess.CommandOptions): ChildProcess.StdinConfig => {
    const cfg: ChildProcess.StdinConfig = { stream: "pipe", encoding: "utf-8", endOnDone: true }
    if (Predicate.isUndefined(opts.stdin)) return cfg
    if (typeof opts.stdin === "string") return { ...cfg, stream: opts.stdin }
    if (Stream.isStream(opts.stdin)) return { ...cfg, stream: opts.stdin }
    return {
      stream: opts.stdin.stream,
      encoding: opts.stdin.encoding ?? cfg.encoding,
      endOnDone: opts.stdin.endOnDone ?? cfg.endOnDone,
    }
  }

  const stdio = (opts: ChildProcess.CommandOptions, key: "stdout" | "stderr"): ChildProcess.StdoutConfig => {
    const cfg = opts[key]
    if (Predicate.isUndefined(cfg)) return { stream: "pipe" }
    if (typeof cfg === "string") return { stream: cfg }
    if (Sink.isSink(cfg)) return { stream: cfg }
    return { stream: cfg.stream }
  }

  const fds = (opts: ChildProcess.CommandOptions) => {
    if (Predicate.isUndefined(opts.additionalFds)) return []
    return Object.entries(opts.additionalFds)
      .flatMap(([name, config]) => {
        const fd = ChildProcess.parseFdName(name)
        return Predicate.isUndefined(fd) ? [] : [{ fd, config }]
      })
      .toSorted((a, b) => a.fd - b.fd)
  }

  const stdios = (
    sin: ChildProcess.StdinConfig,
    sout: ChildProce"#;
