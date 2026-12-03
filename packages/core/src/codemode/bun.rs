//! Rust counterpart of the TypeScript module `romacode/packages/core/src/codemode/bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Extension, Host } from "@romacode/codemode"
//   import { Glob } from "@romacode/util/glob"
//   import { isUtf8 } from "buffer"
//   import { Context, Effect, Option } from "effect"
//   import { constants } from "os"
//   import path from "path"
//   import { fileURLToPath } from "url"
//   import { Environment } from "../environment/index.js"
//   import { EnvironmentPath } from "../environment/path.js"
//   import { FileAccess } from "../file-access.js"
//   import { FileMutation } from "../file-mutation.js"
//   import { FileWrite } from "../file-write.js"
//   import { Permission } from "../permission.js"
//   import { fileDiff } from "../tool/plugin/file-diff.js"
//   import { CodeModeDiffs } from "./diffs.js"
//   import { CodeModeExecution } from "./execution.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Services = String /* FileAccess.Service | FileWrite.Service | FileMutation.Service */; // original: type Services = FileAccess.Service | FileWrite.Service | FileMutation.Service
pub const body_SOURCE: &str = r#"<A>(value: A) => {
  const from = handleOf(value)
  if (!from) return Effect.succeed(value)
  return Effect.map(read(from), (bytes) => new Blob([owned(bytes)], { type: from.type }))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const extension_SOURCE: &str = r#"Extension.make({
  name: "bun",
  modules: { bun: "Bun" },
  globals: {
    Bun: {
      file: open,
      write: Host.fn((args) => writeTo(args[0], args[1], args[2] as { readonly createPath?: boolean } | undefined), {
        type: "async",
        takesFunctions: true,
      }),
      Glob: Host.fn(
        (args) => {
          const pattern = args[0]
          if (typeof pattern !== "string") throw new TypeError("Bun.Glob expects a pattern string.")
          const matches = Glob.matcher(pattern)
          return {
            scan: (options?: string | ScanOptions) => scan(pattern, options),
            scanSync: (options?: string | ScanOptions) => scan(pattern, options),
            // As in Bun, `match` takes a dot file that a scan without `dot` leaves out.
            match: (name: string) => matches(name),
          }
        },
        { constructible: true },
      ),
    },
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const display_SOURCE: &str = r#"(
  name: string,
  args: ReadonlyArray<unknown>,
): { tool: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The session's file services, which the `Bun` global reads and writes through. */
type Host = {
  readonly context: FileAccess.Invocation
  readonly access: FileAccess.Interface
  readonly fileWrite: FileWrite.Interface
  readonly fileMutation: FileMutation.Interface
  readonly permission: Permission.Interface
}
type Range = { readonly offset: number; readonly length: number }

// What a BunFile names: the path as the program wrote it, where it resolved to when `Bun.file` asked to read it, and
// the part of the file a slice covers.
type Handle = { readonly name: string; readonly target: FileAccess.Target; readonly range?: Range }

// A BunFile reaches a program as a copy and comes back as another, but its functions come back as themselves: its
// `bytes` function says which file a value passed to `Bun.write` or `fetch` is, and its type.
const handles = new WeakMap<Function, Handle & { readonly type: string }>()

// A run gets `Bun` only in full Code Mode, which also gives it the session's file services (see `CodeModeTool.create`).
const service = <I, S>(key: Context.Key<I, S>) =>
  Effect.flatMap(Effect.serviceOption(key), (found) =>
    Option.isSome(found)
      ? Effect.succeed(found.value)
      : Effect.die(new Error("Code Mode Bun needs the session's file services.")),
  )

// One file operation, acting for the execute call as a tool does. A permission error reaches the program as core
// reports it; any other failure carries Node's `code`, `syscall` and `path`, so `e.code === "ENOENT"` works.
const call = <A, E>(syscall: string, name: string, body: (host: Host) => Effect.Effect<A, E>) =>
  Effect.gen(function* () {
    return yield* body({
      context: yield* CodeModeExecution.Service,
      access: yield* service(FileAccess.Service),
      fileWrite: yield* service(FileWrite.Service),
      fileMutation: yield* service(FileMutation.Service),
      permission: yield* Permission.Service,
    })
  }).pipe(Effect.mapError((error) => nodeError(error, syscall, name)))

// `Bun.file` asks read permission, and external-directory approval outside the project, once: the file's own reads
// don't ask again, and its writes ask only edit. Bun reads `size` and `lastModified` when a program asks for them. A
// program's copy of the file can't ask later, so they are read here. A missing file has Bun's values for one.
const open = (input: string | URL, options?: { readonly type?: string }) => {
  supports("Bun.file", options, ["type"])
  const name = toPath(input)
  return call("stat", name, (host) =>
    Effect.gen(function* () {
      const target = yield* host.access.authorizeRead(name, host.context)
      const info = yield* followed(target.environment.files, target.absolute).pipe(
        Effect.catchTag("Environment.NotFound", () => Effect.undefined),
      )
      return file(
        { name, target },
        options?.type ?? mime(name),
        info?.size ?? 0,
        Math.trunc(info?.mtimeMs ?? 2 ** 52 - 1),
      )
    }),
  )
}

// A BunFile's own asynchronous function. A function inside a result is called synchronously, and would make the
// program wait for its Effect and throw its failure. Handing the Effect back still pending gives the program a
// promise instead, which a failure rejects.
const later =
  <Args extends ReadonlyArray<unknown>, A, E, R>(run: (...args: Args) => Effect.Effect<A, E, R>) =>
  (...args: Args) =>
    Effect.succeed(run(...args))

// The part of Bun's BunFile that is implemented.
const file = (handle: Handle, type: string, size: number, lastModified: number) => {
  const bytes = later(() => read(handle))
  handles.set(bytes, { ...handle, type })
  const unlink = later(() => remove(handle))
  // As Blob.slice: a negative index counts from the end, and a string in any position is the new type.
  const index = (value: number | string | undefined, fallback: number) => {
    if (typeof value !== "number") return fallback
    return value < 0 ? Math.max(size + value, 0) : Math.min(value, size)
  }
  return {
    name: handle.name,
    type,
    size,
    lastModified,
    text: later(() => read(handle).pipe(Effect.map(decode))),
    // The program catches the SyntaxError JSON.parse throws, as it would from Bun.
    json: later(() =>
      read(handle).pipe(
        Effect.flatMap((bytes) =>
          Effect.try({ try: (): unknown => JSON.parse(decode(bytes)), catch: (error) => error }),
        ),
      ),
    ),
    bytes,
    // The runtime has no ArrayBuffer: one crosses to a program as a Uint8Array.
    arrayBuffer: later(() => read(handle)),
    exists: later(() => exists(handle)),
    stat: later(() => stat(handle)),
    slice: (...args: ReadonlyArray<number | string | undefined>): unknown => {
      const start = index(args[0], 0)
      const length = Math.max(index(args[1], size) - start, 0)
      return file(
        { ...handle, range: { offset: (handle.range?.offset ?? 0) + start, length } },
        args.find((item) => typeof item === "string") ?? type,
        length,
        lastModified,
      )
    },
    write: later((data: unknown) => write(handle, data)),
    delete: unlink,
    unlink,
    writer: (options?: { readonly highWaterMark?: number }) => writer(handle, options),
  }
}

const read = (handle: Handle) =>
  call("open", handle.name, () =>
    Effect.map(
      handle.target.environment.files.read(handle.target.absolute, handle.range),
      // A plain Uint8Array over the same memory: a driver may give a Buffer, which Bun's `bytes()` never does.
      (result) => new Uint8Array(result.bytes.buffer, result.bytes.byteOffset, result.bytes.byteLength),
    ),
  )

// As in Bun, only a file exists: a directory doesn't.
const exists = (handle: Handle) =>
  call("access", handle.name, () =>
    Environment.typeFollowing(handle.target.environment.files, handle.target.absolute).pipe(
      Effect.map((type) => type === "file"),
      Effect.catchTag("Environment.NotFound", () => Effect.succeed(false)),
    ),
  )

// The part of Node's Sta"#;
