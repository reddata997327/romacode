//! Rust counterpart of the TypeScript module `romacode/packages/core/src/ripgrep.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Fiber, Layer, Schema, Stream } from "effect"
//   import { ChildProcess } from "effect/process"
//   import { Entry, Match } from "@romacode/schema/filesystem"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { collectStream, waitForAbort } from "@romacode/util/process"
//   import { TextBoundary } from "@romacode/util/text-boundary"
//   import type { Environment } from "./environment/index.js"
//   import { NonNegativeInt, PositiveInt, RelativePath } from "./schema.js"
//   import { RipgrepBinary } from "./ripgrep/binary.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_SUBMATCHES: i64 = 100;
pub const MAX_LINE_CHARS_SOURCE: &str = r#"2_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct Error {
}

impl Error {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidGlobError {
}

impl InvalidGlobError {
}
#[derive(Debug, Clone, Default)]
pub struct InvalidPatternError {
}

impl InvalidPatternError {
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FindInput {
    pub environment: String /* Environment.Interface */,
    pub cwd: String,
    pub pattern: String,
    pub exclude: Option<Vec<String /* readonly string */>>,
    pub hidden: Option<bool>,
    pub follow: Option<bool>,
    pub signal: Option<AbortSignal>,
    pub onEntry: Option<String /* (entry: Entry) => Effect.Effect<void> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GlobInput {
    pub environment: String /* Environment.Interface */,
    pub cwd: String,
    pub pattern: String,
    pub hidden: Option<bool>,
    pub follow: Option<bool>,
    pub signal: Option<AbortSignal>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GrepInput {
    pub environment: String /* Environment.Interface */,
    pub cwd: String,
    pub pattern: String,
    pub file: Option<String>,
    pub include: Option<String>,
    pub literal: Option<bool>,
    pub caseSensitive: Option<bool>,
    pub signal: Option<AbortSignal>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub find: String /* (input: FindInput) => Effect.Effect<readonly Entry[], Error> */,
    pub glob: String /* (input: GlobInput) => Effect.Effect<readonly Entry[], Error> */,
    pub grep: String /* (input: GrepInput) => Effect.Effect<readonly Match[], Error | InvalidPatternError> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer, deps: [RipgrepBinary.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Small core-owned ripgrep execution adapter. It deliberately exposes raw
 * process-oriented rows, not model text or permission behavior. Search maps
 * these rows into filesystem results; leaf tools own
 * presentation and permission prompts.
 */

const ERROR_BYTES = 8 * 1024
// rg reports data that is not valid UTF-8 as base64 `bytes` instead of `text`.
const RawData = Schema.Union([Schema.Struct({ text: Schema.String }), Schema.Struct({ bytes: Schema.String })])

const RawMatch = Schema.Struct({
  type: Schema.Literal("match"),
  data: Schema.Struct({
    path: RawData,
    lines: RawData,
    line_number: PositiveInt,
    absolute_offset: NonNegativeInt,
    submatches: Schema.Array(
      Schema.Struct({
        match: RawData,
        start: NonNegativeInt,
        end: NonNegativeInt,
      }),
    ),
  }),
})
const decodeJsonRecord = Schema.decodeUnknownEffect(Schema.fromJsonString(Schema.Unknown))

const rawText = (data: typeof RawData.Type) =>
  "text" in data ? data.text : Buffer.from(data.bytes, "base64").toString("utf8")

// A long line shows the part around its first match, not its start, which may be far from the match.
const around = (text: string, at: number) => {
  const start = Math.max(0, Math.min(at - MAX_LINE_CHARS / 2, text.length - MAX_LINE_CHARS))
  const rest = TextBoundary.tail(text, text.length - start)
  return (
    (start > 0 ? "..." : "") + TextBoundary.head(rest, MAX_LINE_CHARS) + (rest.length > MAX_LINE_CHARS ? "..." : "")
  )
}

// rg reports a match's start as a byte offset into the line, which is also its index when the line is ASCII.
const preview = (data: typeof RawData.Type, match = 0) => {
  if ("text" in data)
    return data.text.length <= MAX_LINE_CHARS
      ? data.text
      : around(
          data.text,
          Buffer.byteLength(data.text) === data.text.length
            ? match
            : new TextEncoder().encodeInto(data.text, new Uint8Array(match)).read,
        )
  const bytes = Buffer.from(data.bytes, "base64")
  const text = bytes.toString("utf8")
  return text.length <= MAX_LINE_CHARS ? text : around(text, bytes.subarray(0, match).toString("utf8").length)
}

) {}



) {}











const failure = (message: string, cause?: unknown) => new Error({ message, cause })

const normalizePath = (value: string) =>
  value
    .replace(/^(?:\.[\\/])+/u, "")
    .replace(/^[\\/]+/u, "")
    .replaceAll("\\", "/")

const isInvalidPattern = (stderr: string) =>
  stderr.includes("regex parse error") || stderr.includes("error parsing regex")

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const binary = yield* RipgrepBinary.Service

    const run = <A>(input: {
      readonly environment: Environment.Interface
      readonly cwd: string
      readonly args: string[]
      readonly limit: number
      readonly signal?: AbortSignal
      readonly parse: (line: string) => Effect.Effect<A | undefined, Error>
      readonly pattern?: string
      readonly onItem?: (item: A) => Effect.Effect<void>
    }) => {
      const program = Effect.scoped(
        Effect.gen(function* () {
          const command = !input.environment.rg
            ? yield* failure(`Search is not available on ${input.environment.id} yet.`)
            : input.environment.local
              ? yield* binary.filepath
              : yield* input.environment.rg.pipe(
                  Effect.mapError((cause) => failure(`Unable to resolve ripgrep on ${input.environment.id}`, cause)),
                )
          const handle = yield* input.environment.spawner.spawn(
            ChildProcess.make(command, input.args, { cwd: input.cwd, extendEnv: true, stdin: "ignore" }),
          )
          const stderrFiber = yield* collectStream(handle.stderr, ERROR_BYTES).pipe(
            Effect.map((output) => output.buffer.toString("utf8")),
            Effect.forkScoped,
          )
          let observed = 0
          const rows = yield* Stream.decodeText(handle.stdout).pipe(
            Stream.splitLines,
            Stream.filter((line) => line.length > 0),
            Stream.mapEffect(input.parse),
            Stream.filter((row): row is A => row !== undefined),
            Stream.tap((row) => {
              if (!input.onItem || observed++ >= input.limit) return Effect.void
              return input.onItem(row)
            }),
            Stream.take(input.limit + 1),
            Stream.runCollect,
          )
          const truncated = rows.length > input.limit
          if (truncated) return rows.slice(0, input.limit)

          const code = yield* handle.exitCode
          const stderr = yield* Fiber.join(stderrFiber)
          if (code === 2) {
            // rg 13 omits the program name. Ignore-file diagnostics start with a path and line number.
            const prefix = /^(?:rg: )?error parsing glob /.exec(stderr)
            if (prefix) return yield* new InvalidGlobError({ message: stderr.slice(prefix[0].length).trimEnd() })
          }
          if (input.pattern && code === 2 && isInvalidPattern(stderr)) {
            return yield* new InvalidPatternError({ pattern: input.pattern, message: stderr.trim() })
          }
          if (code !== 0 && code !== 1 && code !== 2) {
            return yield* failure(stderr.trim() || `ripgrep failed with code ${code}`)
          }
          return code === 1 ? [] : rows
        }),
      )
      const abortable = input.signal ? program.pipe(Effect.raceFirst(waitForAbort(input.signal))) : program
      return abortable.pipe(
        Effect.mapError((cause) =>
          cause instanceof Error || cause instanceof InvalidPatternError
            ? cause
            : failure("ripgrep execution failed", cause),
        ),
      )
    }

    return Service.of({
      glob: (input) =>
        run<string>({
          environment: input.environment,
          cwd: input.cwd,
          limit: input.limit,
          signal: input.signal,
          args: [
            "--no-config",
            "--files",
          "#;
