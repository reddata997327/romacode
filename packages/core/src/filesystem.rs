//! Rust counterpart of the TypeScript module `romacode/packages/core/src/filesystem.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Entry, FileSystem, FindInput, Write } from "@romacode/schema/filesystem"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Context, Effect, Layer, Option, PlatformError, Schema, Stream } from "effect"
//   import { Environment } from "./environment/index.js"
//   import { UnavailableError } from "./filesystem/error.js"
//   import { FileSystemSearch } from "./filesystem/search.js"
//   import { Location } from "./location.js"
//   import { AbsolutePath, PositiveInt, RelativePath } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReadInput {
    pub path: RelativePath,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct WriteInput {
    pub path: String,
    pub data: Vec<u8>,
}
#[derive(Debug, Clone, Default)]
pub struct NotFoundError {
}

impl NotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct DirectoryNotFoundError {
}

impl DirectoryNotFoundError {
}
#[derive(Debug, Clone, Default)]
pub struct DirectoryAccessDeniedError {
}

impl DirectoryAccessDeniedError {
}
pub const Content_SOURCE: &str = r#"Schema.Struct({
  uri: Schema.String,
  name: Schema.String.pipe(Schema.optional),
  content: Schema.String,
  encoding: Schema.Literals(["utf8", "base64"]),
  mime: Schema.String,
}).annotate({ identifier: "FileSystem.Content" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Content = String /* typeof Content.Type */; // original: type Content = typeof Content.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListInput {
    pub path: Option<String>,
}
pub const DEFAULT_SEARCH_LIMIT: i64 = 100;
pub const DEFAULT_SEARCH_TIMEOUT_MS_SOURCE: &str = r#"30_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct GlobInput {
}

impl GlobInput {
}
#[derive(Debug, Clone, Default)]
pub struct GrepInput {
}

impl GrepInput {
}
pub const Event_SOURCE: &str = r#"FileSystem.Event"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct File {
    pub mime: String,
    pub size: f64,
    pub mtime: String /* Option.Option<Date> */,
    pub stream: String /* (options?: { */,
    pub offset: Option<f64>,
    pub bytesToRead: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub read: String /* (input: ReadInput) => Effect.Effect<File, NotFoundError | UnavailableError> */,
    pub list: String /* (input?: ListInput) => Effect.Effect<Entry[], NotFoundError | UnavailableError> */,
    pub find: String /* (input: FindInput) => Effect.Effect<Entry[], UnavailableError> */,
    pub write: String /* (input: WriteInput) => Effect.Effect<Write, UnavailableError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer: baseLayer,
  deps: [Environment.node, FSUtil.node, Location.node, FileSystemSearch.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

,
) {
  override get message() {
    return `Directory not found: ${this.directory}`
  }
}

,
) {
  override get message() {
    return `Access denied to directory: ${this.directory}`
  }
}



export { FindInput, Write }

) {}

) {}







const UNAVAILABLE_MESSAGE = "Filesystem is not available in this environment (no execution plane)"

const mapMissing = <A>(
  effect: Effect.Effect<A, Environment.NotFound | Environment.WrongKind | Environment.Failed>,
  target: RelativePath,
): Effect.Effect<A, NotFoundError> =>
  effect.pipe(
    Effect.catchTags({
      "Environment.NotFound": () => Effect.fail(new NotFoundError({ path: target })),
      "Environment.WrongKind": () => Effect.fail(new NotFoundError({ path: target })),
      "Environment.Failed": Effect.die,
    }),
  )

const toStreamError = (target: string, cause: Environment.NotFound | Environment.WrongKind | Environment.Failed) =>
  PlatformError.systemError({
    _tag:
      cause._tag === "Environment.NotFound"
        ? "NotFound"
        : cause._tag === "Environment.WrongKind"
          ? "BadResource"
          : "Unknown",
    module: "FileSystem",
    method: "stream",
    pathOrDescriptor: target,
    cause,
  })

const baseLayer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const environment = yield* Environment.Service
    const fs = yield* FSUtil.Service
    const location = yield* Location.Service
    const search = yield* FileSystemSearch.Service
    const envPath = environment.path
    // A location with no execution plane cannot serve files; every other environment reports real
    // I/O failures through Environment.Failed, which stays a defect instead of a retryable 503.
    const unavailable = !environment.available

    // Directories outside the server host do not live on the host filesystem,
    // so a host realpath probe at boot would consult the wrong filesystem and
    // block construction when no matching local directory exists. Host
    // placements keep boot realpath canonicalization and symlink containment;
    // remote reads enforce lexical containment while isolation lives at the
    // remote sandbox or worker boundary.
    const root = environment.local
      ? yield* fs.realPath(location.directory).pipe(
          // Linux realpath succeeds on an unreadable directory, so probe readability explicitly.
          Effect.tap((real) => fs.access(real, { readable: true })),
          Effect.catch((cause): Effect.Effect<never, DirectoryNotFoundError | DirectoryAccessDeniedError> => {
            if (cause.reason._tag === "NotFound")
              return Effect.fail(new DirectoryNotFoundError({ directory: location.directory, cause }))
            if (FSUtil.isAccessDenied(cause))
              return Effect.fail(new DirectoryAccessDeniedError({ directory: location.directory, cause }))
            return Effect.die(cause)
          }),
        )
      : location.directory

    return Service.of({
      find: (input) =>
        unavailable ? Effect.fail(new UnavailableError({ message: UNAVAILABLE_MESSAGE })) : search.find(input),
      read: Effect.fn("FileSystem.read")(function* (input) {
        if (unavailable) return yield* new UnavailableError({ message: UNAVAILABLE_MESSAGE })
        if (input.path.includes("\u0000")) return yield* new NotFoundError({ path: input.path })
        const absolute = envPath.resolve(location.directory, input.path)
        if (!FSUtil.contains(location.directory, absolute, envPath))
          return yield* new NotFoundError({ path: input.path })
        const realpath = environment.local ? environment.files.realpath : undefined
        const target = realpath ? yield* mapMissing(realpath(absolute), input.path) : absolute
        if (realpath && !FSUtil.contains(root, target, envPath)) return yield* new NotFoundError({ path: input.path })
        // Zero-byte ranged read checks existence, file kind, size, and mtime without transferring file bytes
        // until the caller actually consumes stream().
        const probe = yield* mapMissing(environment.files.read(target, { offset: 0, length: 0 }), input.path)
        return {
          mime: FSUtil.mimeType(target),
          size: probe.info.size,
          mtime: probe.info.mtimeMs > 0 ? Option.some(new Date(probe.info.mtimeMs)) : Option.none(),
          stream: (options) =>
            Environment.stream(environment.files, target, options).pipe(
              Stream.mapError((cause) => toStreamError(target, cause)),
            ),
        } satisfies File
      }),
      list: Effect.fn("FileSystem.list")(function* (input = {}) {
        if (unavailable) return yield* new UnavailableError({ message: UNAVAILABLE_MESSAGE })
        // Navigation can leave the cwd without activating another Location.
        const directory = envPath.resolve(location.directory, input.path ?? ".")
        const items = yield* mapMissing(environment.files.list(directory), RelativePath.make(input.path ?? "."))
        return items
          .flatMap((item) => {
            if (item.type !== "file" && item.type !== "directory") return []
            const absolute = envPath.join(directory, item.name)
            const relative = envPath.relative(location.directory, absolute) || "."
            return [
              Entry.make({
                path: RelativePath.make(relative + (item.type === "directory" ? envPath.sep : "")),
                type: item.type,
              }),
            ]
          })
          .sort((a, b) => (a.type === b.type ? a.path.localeCompare(b.path) : a.type === "directory" ? -1 : 1))
      }),
      // Unlike read, write is not confined to the location so clients can stage files in the
      // environment's temp directory (e.g. /tmp) for tools to reference.
      write: Effect.fn("FileSystem.write")(function* (input) {
        if (unavailable) return yield* new UnavailableError({ message: UNAVAILABLE_MESSAGE })
        const target = envPath.resolve(location.directory, input.path)
        yi"#;
