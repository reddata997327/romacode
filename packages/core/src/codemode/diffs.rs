//! Rust counterpart of the TypeScript module `romacode/packages/core/src/codemode/diffs.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Option, Schema } from "effect"
//   import type { Result } from "@romacode/schema/tool"
//   import type { FileAccess } from "../file-access.js"
//   import { fileDiff } from "../tool/plugin/file-diff.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_PATCH_BYTES_SOURCE: &str = r#"200_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MAX_FILES: i64 = 50;
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Added,
    Deleted,
    Modified,
}
impl Status {
    pub fn as_str(&self) -> &'static str {
        match self {
            Status::Added => "added",
            Status::Deleted => "deleted",
            Status::Modified => "modified",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct File {
    pub file: String,
    pub status: Status,
    pub additions: Option<f64>,
    pub deletions: Option<f64>,
    pub patch: Option<String>,
}
pub type Collector = String /* ReturnType<typeof make> */; // original: type Collector = ReturnType<typeof make>
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const make_SOURCE: &str = r#"(changed: Effect.Effect<unknown> = Effect.void) => {
  const entries: File[] = []
  let budget = MAX_PATCH_BYTES
  return {
    record: (change: File) => {
      if (entries.length >= MAX_FILES) return
      const { patch, ...counts } = change
      const size = patch === undefined ? 0 : Buffer.byteLength(patch)
      if (patch === undefined || size > budget) return void entries.push(counts)
      budget -= size
      entries.push(change)
    },
    files: (): ReadonlyArray<File> => entries.slice(),
    /** Reports the changes recorded so far, as the program runs. */
    changed,
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const record_SOURCE: &str = r#"(change: File) =>
  Effect.flatMap(Effect.serviceOption(Service), (found) => {
    if (Option.isNone(found)) return Effect.void
    found.value.record(change)
    return found.value.changed
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const written_SOURCE: &str = r#"(target: FileAccess.Target, status: Status, preview: ReturnType<typeof fileDiff> | undefined) =>
  status === "modified" && preview && preview.additions === 0 && preview.deletions === 0
    ? Effect.void
    : record(
        preview
          ? {
              file: target.resource,
              status,
              additions: preview.additions,
              deletions: preview.deletions,
              patch: preview.patch,
            }
          : { file: target.resource, status },
      )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const appended_SOURCE: &str = r#"(target: FileAccess.Target, status: Status, text: string | undefined) =>
  record(
    text === undefined
      ? { file: target.resource, status }
      : { file: target.resource, status, additions: lines(text), deletions: 0 },
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const changes_SOURCE: &str = r#"(tool: string, input: unknown, result: Result): ReadonlyArray<File> => {
  if (tool === "edit" || tool === "patch")
    return Option.match(decodeFiles(result.metadata), {
      onNone: () => [],
      onSome: ({ files }) =>
        files.flatMap((value) =>
          Option.toArray(decodeFile(value)).map(({ status = "modified", ...file }) => ({ ...file, status })),
        ),
    })
  if (tool !== "write") return []
  const args = Option.getOrUndefined(decodeWrite(input))
  const match =
    typeof result.output === "string" ? /^(Created|Wrote) file successfully: (.+)$/.exec(result.output) : null
  if (!args || !match) return []
  const file = match[2]!
  if (match[1] === "Wrote") return [{ file, status: "modified" }]
  const diff = fileDiff(file, "", args.content, "added")
  return [{ file, status: "added", additions: diff.additions, deletions: 0, patch: diff.patch }]
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const around_SOURCE: &str = r#"<E, R>(collector: Collector, tool: string, input: unknown, effect: Effect.Effect<Result, E, R>) =>
  Effect.tap(effect, (result) => {
    const found = changes(tool, input, result)
    found.forEach(collector.record)
    return found.length > 0 ? collector.changed : Effect.void
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The most patch text an execute call keeps on its part; changes past it keep only their counts. */
/** The most changes an execute call lists. */
/** One change a program made to a file, in the order it made them. Counts are absent where they aren't known. */
/** The changes a Code Mode program made to files. Nothing here reads a file: each change brings its own diff. */


// Each change is kept as it arrives, within the budget: past MAX_FILES it is dropped, and past the patch budget it
// keeps only its counts.
/** Records a change when the run has a collector. */
/**
 * A change written in full: the diff the write path already built for its permission request, or what is known. An
 * overwrite that changed nothing is no change.
 */
/** Text added to the end of a file: its lines are what it adds, counted without reading the file. */
const lines = (text: string) => {
  if (text === "") return 0
  let count = 1
  for (let index = text.indexOf("\n"); index !== -1; index = text.indexOf("\n", index + 1)) count++
  return count - Number(text.endsWith("\n"))
}

const ChangedFile = Schema.Struct({
  file: Schema.String,
  status: Schema.optional(Schema.Literals(["added", "deleted", "modified"])),
  additions: Schema.optional(Schema.Number),
  deletions: Schema.optional(Schema.Number),
  patch: Schema.optional(Schema.String),
})

const decodeFiles = Schema.decodeUnknownOption(Schema.Struct({ files: Schema.Array(Schema.Unknown) }))
const decodeFile = Schema.decodeUnknownOption(ChangedFile)
const decodeWrite = Schema.decodeUnknownOption(Schema.Struct({ path: Schema.String, content: Schema.String }))

/**
 * The changes an inner call made, from its own result. Edit and patch return each file's diff in `metadata.files`.
 * Write returns none, so its change comes from what it was asked to write: a created file's lines are its content;
 * an overwrite's counts aren't known without reading the file.
 */
/** Runs an inner tool call and records the changes its result reports. */"#;
