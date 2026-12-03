//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/read-filesystem.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { pathToFileURL } from "url"
//   import { TextBoundary } from "@romacode/util/text-boundary"
//   import { Effect, Schema } from "effect"
//   import { Environment } from "../environment/index.js"
//   import type { Files } from "../environment/index.js"
//   import { Mime } from "../mime.js"
//   import { AbsolutePath, NonNegativeInt, PositiveInt } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_READ_LINES_SOURCE: &str = r#"2_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_READ_BYTES_SOURCE: &str = r#"50 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_MEDIA_INGEST_BYTES_SOURCE: &str = r#"20 * 1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const EXCERPT_CHARS_SOURCE: &str = r#"2_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MEDIA_MIMES_SOURCE: &str = r#"new Set(["image/png", "image/jpeg", "image/gif", "image/webp", "application/pdf"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct BinaryFileError {
}

impl BinaryFileError {
}
#[derive(Debug, Clone, Default)]
pub struct MediaIngestLimitError {
}

impl MediaIngestLimitError {
}
#[derive(Debug, Clone, Default)]
pub struct PathKindError {
}

impl PathKindError {
}
#[derive(Debug, Clone, Default)]
pub struct DirectoryOffsetError {
}

impl DirectoryOffsetError {
}
pub type ReadError = String /* | Environment.NotFound
  | Environment.Failed
  | BinaryFileError
  | MediaIngestLimitError
  | PathKindError
  | DirectoryOffsetError */; // original: type ReadError = | Environment.NotFound
  | Environment.Failed
  | BinaryFileError
  | MediaIngestLimitError
  | PathKindError
  | DirectoryOffsetError
pub const PageInput_SOURCE: &str = r#"Schema.Struct({
  offset: Schema.optionalKey(Schema.Int),
  limit: Schema.optionalKey(NonNegativeInt),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type PageInput = String /* typeof PageInput.Type */; // original: type PageInput = typeof PageInput.Type
pub const TextContent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("text"),
  offset: PositiveInt,
  next: Schema.optionalKey(PositiveInt).annotate({
    description: "The line to continue reading from. Absent when the content reaches the end of the file.",
  }),
  content: Schema.String,
}).annotate({ identifier: "ReadTool.TextContent" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type TextContent = String /* typeof TextContent.Type */; // original: type TextContent = typeof TextContent.Type
pub type TextPage = String /* TextContent & { readonly lineCount: number */; // original: type TextPage = TextContent & { readonly lineCount: number
pub type OversizedLine = String /* { readonly line: number */; // original: type OversizedLine = { readonly line: number
pub const DirectoryContent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("directory"),
  next: Schema.optionalKey(PositiveInt).annotate({
    description: "The entry to continue reading from. Absent when the listing reaches the last entry.",
  }),
  entries: Schema.Array(Schema.String),
}).annotate({ identifier: "ReadTool.DirectoryContent" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type DirectoryContent = String /* typeof DirectoryContent.Type */; // original: type DirectoryContent = typeof DirectoryContent.Type
pub const MediaContent_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("media"),
  mime: Schema.String,
  name: Schema.optionalKey(Schema.String),
  uri: Schema.String,
}).annotate({ identifier: "ReadTool.MediaContent" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaContent = String /* typeof MediaContent.Type */; // original: type MediaContent = typeof MediaContent.Type
pub const Output_SOURCE: &str = r#"Schema.Union([TextContent, DirectoryContent, MediaContent])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Output = String /* typeof Output.Type */; // original: type Output = typeof Output.Type
pub type Media = String /* MediaContent & { readonly name: string */; // original: type Media = MediaContent & { readonly name: string
pub const read_SOURCE: &str = r#"Effect.fn("ReadTool.read")(function* (
  files: Files,
  input: AbsolutePath,
  resource: string,
  page: PageInput = {},
) {
  const virtual = resource.startsWith("skill://")
  const first = yield* files.read(input, { offset: 0, length: FIRST_CHUNK }).pipe(
    Effect.catchTag("Environment.WrongKind", (error) =>
      Effect.gen(function* () {
        if (error.actual !== "directory") return yield* new PathKindError({ resource, expected: "a file or directory" })
        if (page.offset !== undefined && page.offset < 0) return yield* new DirectoryOffsetError({ resource })
        return yield* files.list(input).pipe(
          Effect.map((entries) => list(entries, page, virtual ? "/" : path.sep)),
          Effect.catchTag("Environment.WrongKind", () =>
            Effect.fail(new PathKindError({ resource, expected: "a file or directory" })),
          ),
        )
      }),
    ),
  )
  if ("type" in first) return first

  const media = Mime.detectMedia(first.bytes)
  if (media && MEDIA_MIMES.has(media)) {
    if (first.info.size > MAX_MEDIA_INGEST_BYTES)
      return yield* new MediaIngestLimitError({ resource, maximumBytes: MAX_MEDIA_INGEST_BYTES })
    const whole = yield* readFile(files, input, resource)
    return {
      type: "media" as const,
      uri: virtual ? resource : pathToFileURL(input).href,
      mime: media,
      name: virtual ? path.posix.basename(input) : path.basename(input),
      bytes: whole.bytes,
    }
  }

  const paged = first.info.size > MAX_RE ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const FIRST_CHUNK = 256 * 1024
const MAX_SCAN_CHUNK = 4 * 1024 * 1024
const TAIL_LINES = 100
// Enough UTF-8 bytes for the excerpt, including a BOM and a partial code point at the end.
const EXCERPT_BYTES = 4 * (EXCERPT_CHARS + 1)
) {
  override get message() {
    return `Cannot read binary file: ${this.resource}`
  }
}

,
) {
  override get message() {
    return `Media exceeds ${this.maximumBytes} byte ingestion limit: ${this.resource}`
  }
}

) {
  override get message() {
    return `Path is not ${this.expected}: ${this.resource}`
  }
}

) {
  override get message() {
    return `A negative offset only works for files, and ${this.resource} is a directory`
  }
}

// The line count stays out of the tool output, which reads like a file length; formatting needs it to place a trailing newline.
 readonly oversized?: OversizedLine }
/** A line with more bytes than a page holds. It is never returned whole; a page starting on it carries only it. */
 readonly bytes: number; readonly excerpt: string }

// Media bytes travel beside the reference so the tool can attach them without storing them in its output.
 readonly bytes: Uint8Array }

 keep it in whole-file content.
    const count = lines.at(-1) === "" ? lines.length - 1 : lines.length
    if (count <= MAX_READ_LINES && Buffer.byteLength(content) <= MAX_READ_BYTES)
      return { type: "text" as const, content, offset: 1, lineCount: count }
  }

  return yield* textPage(files, input, resource, first, page)
})

const readFile = (
  files: Files,
  input: AbsolutePath,
  resource: string,
  range?: { readonly offset: number; readonly length: number },
) =>
  files
    .read(input, range)
    .pipe(
      Effect.catchTag("Environment.WrongKind", () => Effect.fail(new PathKindError({ resource, expected: "a file" }))),
    )

// The first line ending in a chunk may have started many chunks earlier.
type Checkpoint = { byte: number; length: number; firstLine: number; start: number; lastLine: number }

const textPage = Effect.fnUntraced(function* (
  files: Files,
  input: AbsolutePath,
  resource: string,
  first: { bytes: Uint8Array; info: { size: number } },
  page: PageInput,
) {
  const requested = page.offset || 1
  const limit = Math.min(page.limit || MAX_READ_LINES, MAX_READ_LINES)
  const checkpoints: Checkpoint[] = []
  const entries: string[] = []
  let size = 0
  let from = requested
  let tail = false
  let consumed = 0
  let next: number | undefined
  let firstNul = Infinity
  let oversized: OversizedLine | undefined
  const decoder = new TextDecoder("utf-8", { ignoreBOM: true })

  const range = (offset: number, length: number) => readFile(files, input, resource, { offset, length })
  const reread = Effect.fnUntraced(function* (offset: number, length: number) {
    const { bytes } = yield* range(offset, length)
    if (bytes.length === length) return bytes
    const result = new Uint8Array(length)
    result.set(bytes)
    let filled = bytes.length
    while (filled < length) {
      const more = yield* range(offset + filled, length - filled)
      if (more.bytes.length === 0) break
      result.set(more.bytes, filled)
      filled += more.bytes.length
    }
    return result.subarray(0, filled)
  })

  // Select complete lines in this chunk. Only a line that began in an earlier chunk needs a separate read.
  const collect = Effect.fnUntraced(function* (point: Checkpoint, chunk: Uint8Array) {
    let start = point.start
    let local = Math.max(0, start - point.byte)
    for (let line = point.firstLine; line < from && local < chunk.length; local++) {
      if (chunk[local] !== 10) continue
      line++
      start = point.byte + local + 1
    }
    for (let line = Math.max(point.firstLine, from); line <= point.lastLine; line++) {
      if (!tail && (entries.length >= limit || size >= MAX_READ_BYTES)) {
        next = line
        return
      }
      const lf = chunk.indexOf(10, local)
      const end = point.byte + (lf < 0 ? chunk.length : lf)
      const bytes = end - start
      const tooLarge = bytes > MAX_READ_BYTES
      if (tooLarge && !tail && entries.length > 0) {
        next = line
        return
      }
      const length = tooLarge ? EXCERPT_BYTES : bytes
      const data =
        start >= point.byte
          ? chunk.subarray(start - point.byte, start - point.byte + length)
          : start + length <= first.bytes.length
            ? first.bytes.subarray(start, start + length)
            : yield* reread(start, length)
      let text = decoder.decode(data)
      // Single-chunk pages decode from byte zero. Streamed pages decode from the selected line,
      // except a past-end tail, whose embedded BOM remains content.
      if (
        text.startsWith("\uFEFF") &&
        (start === 0 || (!tail && line === from && first.bytes.length < first.info.size))
      )
        text = text.slice(1)
      if (tooLarge) {
        oversized = { line, bytes, excerpt: TextBoundary.head(text, EXCERPT_CHARS) }
        consumed = end + Number(lf >= 0)
        if (!tail) {
          if (consumed < first.info.size) next = line + 1
          return
        }
        // A tail keeps only the lines after it.
        entries.length = 0
        size = 0
        from = line + 1
      } else {
        if (text.endsWith("\r")) text = text.slice(0, -1)
        const cost = Buffer.byteLength(text) + (entries.length > 0 ? 1 : 0)
        if (!tail && entries.length > 0 && size + cost > MAX_READ_BYTES) {
          next = line
          return
        }
        entries.push(text)
        size += cost
        consumed = end + Number(lf >= 0)
      }
      local = lf + 1
      start = end + 1
    }
  })

  let byte = 0
  let total = 0
  let start = 0
  let chunk = first.bytes
  let lastByte = 0
  while (chunk.length > 0) {
    lastByte = byte
    if (firstNul === Infinity) {
      const nul = chunk.indexOf(0)
      if (nul >= 0) firstNul = byte + nul
    }
    let count = 0
    for (let i = 0; i < chunk.length; i++) count += Number(chunk[i] === 10)"#;
