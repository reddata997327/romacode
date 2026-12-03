//! Rust counterpart of the TypeScript module `romacode/packages/core/src/environment/files.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema, Stream } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FileType_SOURCE: &str = r#"Schema.Literals(["file", "directory", "symlink", "other"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type FileType = String /* typeof FileType.Type */; // original: type FileType = typeof FileType.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileInfo {
    pub type: FileType,
    pub size: f64,
    pub mtimeMs: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DirEntry {
    pub name: String,
    pub type: FileType,
}
#[derive(Debug, Clone, Default)]
pub struct NotFound {
}

impl NotFound {
}
#[derive(Debug, Clone, Default)]
pub struct WrongKind {
}

impl WrongKind {
}
#[derive(Debug, Clone, Default)]
pub struct Failed {
}

impl Failed {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FilesImpl {
    pub read: String /* ( */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Files {
    pub realpath: Option<String /* (path: string) => Effect.Effect<string, NotFound | Failed> */>,
    pub stream: Option<String /* (path: string, options?: StreamOptions) => Stream.Stream<Uint8Array, NotFound | WrongKind | Failed> */>,
}
pub const typeFollowing_SOURCE: &str = r#"(files: Files, path: string) =>
  files.stat(path).pipe(
    Effect.flatMap((info) =>
      info.type === "symlink"
        ? files.read(path, { offset: 0, length: 0 }).pipe(
            Effect.map((result) => result.info.type),
            Effect.catchTag("Environment.WrongKind", (error) => Effect.succeed(error.actual)),
          )
        : Effect.succeed(info.type),
    ),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const exists_SOURCE: &str = r#"(files: Files, path: string) =>
  typeFollowing(files, path).pipe(
    Effect.as(true),
    Effect.catchTag("Environment.NotFound", () => Effect.succeed(false)),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreamOptions {
    pub offset: Option<f64>,
    pub bytesToRead: Option<f64>,
}
pub const paginate_SOURCE: &str = r#"<E>(
  options: StreamOptions | undefined,
  chunkBytes: number,
  read: (offset: number, length: number) => Effect.Effect<Uint8Array, E>,
): Stream.Stream<Uint8Array, E> => {
  const start = Math.max(0, options?.offset ?? 0)
  const end = options?.bytesToRead === undefined ? Infinity : start + Math.max(0, options.bytesToRead)
  if (end <= start) return Stream.empty
  return Stream.paginate(start, (offset) => {
    const length = Math.min(chunkBytes, end - offset)
    return Effect.map(read(offset, length), (bytes) => {
      const next = offset + bytes.length
      const done = bytes.length < length || next >= end
      return [bytes.length > 0 ? [bytes] : [], done ? Option.none() : Option.some(next)] as const
    })
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const stream_SOURCE: &str = r#"(
  files: Files,
  path: string,
  options?: StreamOptions,
): Stream.Stream<Uint8Array, NotFound | WrongKind | Failed> =>
  files.stream
    ? files.stream(path, options)
    : paginate(options, REMOTE_CHUNK_BYTES, (offset, length) =>
        Effect.map(files.read(path, { offset, length }), (result) => result.bytes),
      )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#") {}

) {}

) {}

 string,
    range?: { readonly offset: number; readonly length: number },
  ) => Effect.Effect<{ readonly info: FileInfo; readonly bytes: Uint8Array }, NotFound | WrongKind | Failed>
  readonly write: (path: string, bytes: Uint8Array) => Effect.Effect<void, Failed>
  /** Describes the path entry itself, so a final symlink is reported as `symlink` rather than followed. */
  readonly stat: (path: string) => Effect.Effect<FileInfo, NotFound | Failed>
  /** Follows a final symlink to the listed directory while preserving each returned entry's own type. */
  readonly list: (path: string) => Effect.Effect<ReadonlyArray<DirEntry>, NotFound | WrongKind | Failed>
  readonly remove: (path: string) => Effect.Effect<void, Failed>
  readonly move: (from: string, to: string) => Effect.Effect<void, NotFound | Failed>
  readonly mkdir: (path: string) => Effect.Effect<void, Failed>
  /** Adds bytes to the end of a file, creating it when missing. */
  readonly append: (path: string, bytes: Uint8Array) => Effect.Effect<void, Failed>
}



/**
 * Derives a follow-stat kind from the lstat-like Files contract. A dangling
 * symlink fails with `NotFound`.
 */
/** Follows a final symlink, so a dangling symlink does not exist. */


const REMOTE_CHUNK_BYTES = 4 * 1024 * 1024

/** Streams a file using the backend's native handle stream when available, or chunked `read` pagination otherwise. */"#;
