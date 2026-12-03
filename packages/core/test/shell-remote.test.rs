//! Rust counterpart of the TypeScript module `romacode/packages/core/test/shell-remote.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { stat } from "node:fs/promises"
//   import path from "node:path"
//   import {
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { ExitCode, makeHandle, ProcessId } from "effect/process/ChildProcessSpawner"
//   import { TestClock } from "effect/testing"
//   import { Config } from "@romacode/core/config"
//   import { Document, Info } from "@romacode/schema/config"
//   import { ConfigToolOutput } from "@romacode/schema/config/tool-output"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { EnvironmentHost } from "@romacode/core/environment/host"
//   import { Environment, EnvironmentDriver, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { EnvironmentPath } from "@romacode/core/environment/path"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Flag } from "@romacode/core/flag"
//   import { Location } from "@romacode/core/location"
//   import { Machine } from "@romacode/core/machine/index"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Shell } from "@romacode/core/shell"
//   import { ShellCapture } from "@romacode/core/shell/capture"
//   import { Workspace } from "@romacode/core/workspace"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const makeRemoteEnv = (
  id: string,
  options: {
    readonly chunks?: Uint8Array[]
    readonly pathRules?: path.PlatformPath
    readonly home?: string
    readonly trapTerm?: boolean
    readonly onSignal?: (signal: string) => void
  } = {},
) => {
  const memory = makeMemoryDriver()
  const writes: Array<{ op: "write" | "append" | "remove"; path: string; bytes: number }> = []
  const baseFiles = Environment.makeFiles(memory)
  const files: Environment.Files = {
    ...baseFiles,
    write: (file, bytes) =>
      Effect.sync(() => void writes.push({ op: "write", path: file, bytes: bytes.length })).pipe(
        Effect.andThen(baseFiles.write(file, bytes)),
      ),
    append: (file, bytes) =>
      Effect.sync(() => void writes.push({ op: "append", path: file, bytes: bytes.length })).pipe(
        Effect.andThen(baseFiles.append(file, bytes)),
      ),
    remove: (file) =>
      Effect.sync(() => void writes.push({ op: "remove", path: file, bytes: 0 })).pipe(
        Effect.andThen(baseFiles.remove(file)),
      ),
  }

  const spawned: ChildProcess.Command[] = []
  const spawner = ChildProcessSpawner.make((command) =>
    Effect.gen(function* () {
      spawned.push(command)
      const exited = yield* Deferred.make<ExitCode, CrossSpawnSpawner.KilledBySignal>()
      const stream =
        options.trapTerm === true
          ? Stream.never.pipe(Stream.interruptWhen(Deferred.await(exited).pipe(Effect.ignore)))
          : Stream.fromIterable(options.chunks ?? [Buffer.from("ok\n")])
      if (options.trapTerm !== true) yield* Deferred.succeed(exited, ExitCode(0))
      return makeHandle({
        pid: ProcessId(42),
        exitCode: Deferred.await(exited).pipe(
          Effect.mapError((signal) =>
            PlatformError.systemError({ _tag: "Unknown", module: "Test", method: "exitCode", cause: signal }),
          ),
        ),
        isRunning: Deferred.isDone(exited).pipe(Effect.map((done) => !done)),
        kill: (killOptions) =>
          Effect.gen(function* () {
            const sig = killOptions?.killSignal ?? "SIGTERM"
            options.onSignal?.(sig)
            if (!options.trapTerm || sig === "SIGKILL") {
              yield* Deferred.fail(exited, new CrossSpawnSpawner.KilledBySignal(sig as NodeJS.Signals))
            }
          }),
        stdin: Sink.drain,
        stdout: stream,
        stderr: Stream.empty,
        all: stream,
        getInputFd: () => Sink.drain,
        getOutputFd: () => Stream.empty,
        unref: Effect.succeed(Effect.void),
      })
    }),
  )

  const env: Environment.Interface = {
    id: Environment.ID.make(id),
    local: false,
    available: true,
    path: options.pathRules ?? path.posix,
    shell: "sh",
    ...(options.home !== undefined ? { home: Effect.succeed(options.home) } : {}),
    files,
    spawner,
  }
  return { env, writes, spawned }
}

const makeStreamingRemoteEnv = Effect.fnUntraced(function* (
  options: {
    readonly id?: string
    readonly pid?: number
    readonly home?: string
    readonly exitedImmediately?: boolean
    readonly wrapFiles?: (base: Environment.Files) => Environment.Files
    readonly onSpawned?: () => Effect.Effect<void>
    readonly onFinalized?: () => Effect.Effect<void>
  } = {},
) {
  const memory = makeMemoryDriver()
  const baseFiles = Environment.makeFiles(memory)
  const files = options.wrapFiles ? options.wrapFiles(baseFiles) : baseFiles
  const chunks = yield* Queue.unbounded<
    { readonly bytes: Uint8Array; readonly consumed?: Deferred.Deferred<void> },
    Cause.Done
  >()
  const exited = yield* Deferred.make<ExitCode>()
  if (options.exitedImmediately) yield* Deferred.succeed(exited, ExitCode(0))
  const stream = Stream.unfold<Deferred.Deferred<void> | undefined, Uint8Array, never, never>(
    undefined,
    (prevConsumed) =>
      Effect.gen(function* () {
        if (prevConsumed) yield* Deferred.succeed(prevConsumed, undefined)
        const next = yield* Queue.take(chunks).pipe(Effect.catchTag("Done", () => Effect.succeed(undefined)))
        return next ? ([next.bytes, next.consumed] as const) : undefined
      }),
  )
  const env: Environment.Interface = {
    id: Environment.ID.make(options.id ?? "pro"),
    local: false,
    available: true,
    path: path.posix,
    shell: "sh",
    ...(options.home !== undefined ? { home: Effect.succeed(options.home) } : {}),
    files,
    spawner: ChildProcessSpawner.make(() =>
      Effect.acquireRelease(
        Effect.succeed(
          makeHandle({
            pid: ProcessId(options.pid ?? 7),
            exitCode: Deferred.await(exited),
            isRunning: Deferred.isDone(exited).pipe(Effect.map((done) => !done)),
            kill: () => Deferred.succeed(exited, ExitCode(0)).pipe(Effect.andThen(Queue.end(chunks)), Effect.asVoid),
            stdin: Sink.drain,
            stdout: stream,
            stderr: Stream.empty,
            all: stream,
            getInputFd: () => Sink.drain,
            getOutputFd: () => Stream.empty,
            unref: Effect.succeed(Effect.void),
          }),
        ),
        () => options.onFinalized?.() ?? Effect.void,
      ).pipe(Effect.tap(() => options.onSpawned?.() ?? Effect.void)),
    ),
  }
  return {
    env,
    files,
    baseFiles,
    offer: (bytes: Uint8Array) => Queue.offer(chunks, { bytes }).pipe(Effect.asVoid),
    emit: (bytes: Uint8Array) =>
      Effect.gen(function* () {
        const consumed = yield* Deferred.make<void>()
        yield* Queue.offer(chunks, { bytes, consumed })
        yield* Deferred.await(consumed)
      }),
    end: () => Queue.end(chunks).pipe(Effect.asVoid),
    exit: (code = 0) => Deferred.succeed(exited, ExitCode(code)).pipe(Effect.asVoid),
  }
})

const shellLayer = (extra: LayerNode.Replacements = []) =>
  AppNodeBuilder.build(LayerNode.group([Shell.node, Environment.node, Location.node]), [
    Location.node.replace(tempLocationLayer),
    Global.node.replace(tempGlobalLayer),
    Config.node.replace(Config.testLayer()),
    Per"#;
