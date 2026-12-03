//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/instructions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { PlatformPath } from "path"
//   import { Context, Effect, Layer, Option, Ref, Result, Schema } from "effect"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { comparablePathKey, containsDirectory, sameDirectory } from "@romacode/util/path"
//   import { Bus } from "../bus.js"
//   import { Database } from "../database/database.js"
//   import { Environment } from "../environment/index.js"
//   import { EnvironmentPath } from "../environment/path.js"
//   import type { FileAccess } from "../file-access.js"
//   import { InstructionDiscovery } from "../instruction-discovery.js"
//   import { Instructions } from "../instructions/index.js"
//   import { Location } from "../location.js"
//   import { SessionEvent } from "./event.js"
//   import { MessageDecodeError } from "./error.js"
//   import { SessionHistory } from "./history.js"
//   import { SessionMessage } from "./message.js"
//   import { SessionSchema } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_BYTES_SOURCE: &str = r#"512 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub discover: String /* (input: { */,
    pub sessionID: String /* SessionSchema.ID */,
    pub target: String /* FileAccess.Target */,
    pub isDirectory: bool,
    pub names: String /* ReadonlyArray<string> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
// Original TypeScript signature (returns string[]).
pub fn ancestors(_start: String, _stop: String, _rules: PlatformPath) {
    // const dirs: string[] = []
    //   let current = start
    //   while (true) {
    //     dirs.push(current)
    //     if (stop !== undefined && sameDirectory(current, stop)) break
    //     const parent = rules.dirname(current)
    //     if (parent === current) break
    //     current = parent
    //   }
    //   return dirs
}
pub const readFile_SOURCE: &str = r#"(
  environment: Pick<Environment.Interface, "files" | "available">,
  target: string,
  displayPath = target,
): Effect.Effect<InstructionDiscovery.File | Instructions.Unavailable | undefined> =>
  !environment.available
    ? Effect.undefined
    : // One bounded read follows symlinks and rejects oversized targets before decoding.
      Effect.result(environment.files.read(target, { offset: 0, length: MAX_BYTES + 1 })).pipe(
        Effect.map((file) => {
          if (Result.isFailure(file))
            return file.failure._tag === "Environment.Failed" && !isAccessDenied(file.failure.cause)
              ? Instructions.unavailable
              : undefined
          if (file.success.info.size > MAX_BYTES || file.success.bytes.byteLength > MAX_BYTES) return undefined
          return new InstructionDiscovery.File({
            path: displayPath,
            content: decoder.decode(file.success.bytes),
          })
        }),
      )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const readFirst_SOURCE: &str = r#"(
  environment: Pick<Environment.Interface, "files" | "available">,
  targets: ReadonlyArray<string>,
  formatPath: (filepath: string) => string = (filepath) => filepath,
): Effect.Effect<InstructionDiscovery.File | Instructions.Unavailable | undefined> =>
  Effect.forEach(targets, (target) => readFile(environment, target, formatPath(target)), {
    concurrency: "unbounded",
  }).pipe(Effect.map((outcomes) => outcomes.find((outcome) => outcome !== undefined)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const discoverUp_SOURCE: &str = r#"Effect.fn("SessionInstructions.discoverUp")(function* (options: {
  readonly environment: Pick<Environment.Interface, "files" | "path" | "available">
  readonly start: string
  readonly stop?: string
  readonly names: ReadonlyArray<string>
  readonly exclude?: ReadonlySet<string>
  readonly formatPath?: (filepath: string) => string
}) {
  const outcomes = yield* Effect.forEach(
    ancestors(options.start, options.stop, options.environment.path),
    (dir) =>
      readFirst(
        options.environment,
        options.names
          .map((name) => options.environment.path.join(dir, name))
          .filter((target) => !options.exclude?.has(target)),
        options.formatPath,
      ),
    { concurrency: "unbounded" },
  )
  return {
    files: outcomes.filter((item): item is InstructionDiscovery.File => item instanceof InstructionDiscovery.File),
    unavailable: outcomes.some((item) => item === Instructions.unavailable),
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeLocationNode({
  service: Service,
  layer,
  deps: [Bus.node, Database.node, Environment.node, FSUtil.node, Location.node],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Guidance belongs in context; a file this large is not guidance, so it is skipped instead of crowding out history.
const decoder = new TextDecoder()

const InjectedMetadata = Schema.Struct({
  instruction: Schema.Struct({ paths: Schema.Array(Schema.String) }),
})





/** Walks upward from `start` via `rules`, stopping inclusively at `stop` (when given) or the filesystem root. */


/** Reads candidate paths in priority order; returns the first found file, `unavailable`, or `undefined`. */
/** Walks upward through `environment.files`, picking the highest-priority instruction file per directory. */
const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const bus = yield* Bus.Service
    const database = yield* Database.Service
    const environment = yield* Environment.Service
    const fs = yield* FSUtil.Service
    const location = yield* Location.Service
    const root = environment.local
      ? yield* fs.resolve(location.project.directory)
      : environment.path.resolve(location.project.directory)
    // In-memory claim guards concurrent same-step reads; released on settle so compaction/revert re-injects.
    const inFlight = yield* Ref.make<Map<SessionSchema.ID, Set<string>>>(new Map())

    const discover = Effect.fn("SessionInstructions.discover")(function* (input: Parameters<Interface["discover"]>[0]) {
      const targetEnv = input.target.environment
      // Skip external reads on this Location's environment; paired-machine reads still walk their ancestors.
      if (targetEnv.id === environment.id && input.target.externalDirectory !== undefined) return
      const rules = targetEnv.path
      const resolve = (value: string) => (targetEnv.local ? fs.resolve(value) : Effect.succeed(rules.resolve(value)))
      const resolved = yield* resolve(input.target.absolute)
      const start = input.isDirectory ? resolved : rules.dirname(resolved)
      // Stop exclusive of the active cwd on the target environment and (on this Location's
      // environment) the Location root, both already covered by initial/cwd instructions.
      // For paired-machine reads inside that machine's home directory, stop inclusively at home.
      const exclusiveStop =
        targetEnv.id === input.workingDirectory.environment.id
          ? yield* resolve(input.workingDirectory.absolute)
          : undefined
      const resolvedLocation = targetEnv.id === environment.id ? yield* resolve(location.directory) : undefined
      const home =
        targetEnv.id !== environment.id && targetEnv.home
          ? yield* targetEnv.home.pipe(Effect.catchCause(() => Effect.undefined))
          : undefined
      const resolvedHome = home ? yield* resolve(home) : undefined
      const inclusiveStop =
        resolvedHome !== undefined && containsDirectory(resolvedHome, start) ? resolvedHome : undefined
      const format = (filepath: string) =>
        targetEnv.id === environment.id ? filepath : EnvironmentPath.format(targetEnv.id, filepath)
      const isExcluded = (dir: string) =>
        (exclusiveStop !== undefined && containsDirectory(dir, exclusiveStop)) ||
        (resolvedLocation !== undefined && containsDirectory(dir, resolvedLocation))
      const walked: string[] = []
      let current = start
      while (true) {
        if (isExcluded(current)) break
        walked.push(current)
        if (inclusiveStop !== undefined && sameDirectory(current, inclusiveStop)) break
        const parent = rules.dirname(current)
        if (parent === current) break
        current = parent
      }
      // If the read file itself is the top-priority instruction in its directory, skip that directory so we
      // neither re-inject it nor fall back to CLAUDE.md in the same directory.
      const dirs = walked
        .filter(
          (dir) =>
            input.isDirectory || input.names.length === 0 || !sameDirectory(rules.join(dir, input.names[0]), resolved),
        )
        .map((dir) => ({ dir, key: normalizeKey(format(dir)) }))
      if (dirs.length === 0) return

      const claimed = yield* Ref.modify(inFlight, (map) => {
        const existing = map.get(input.sessionID) ?? new Set<string>()
        const newlyClaimed = dirs.filter((entry) => !existing.has(entry.key))
        if (newlyClaimed.length === 0) return [newlyClaimed, map]
        const next = new Map(map)
        next.set(input.sessionID, new Set([...existing, ...newlyClaimed.map((entry) => entry.key)]))
        return [newlyClaimed, next]
      })
      if (claimed.length === 0) return

      yield* Effect.gen(function* () {
        const alreadyInjected = yield* previouslyInjected(database.db, input.sessionID)
        // Skip already-injected files and lower-priority fallbacks before hitting the wire, while still
        // probing higher-priority names (e.g. a newly created AGENTS.md above a previously injected CLAUDE.md).
        const pending = claimed
          .map((entry) => {
            const injected = input.names.findIndex((name) =>
              alreadyInjected.has(normalizeKey(format(rules.join(entry.dir, name)))),
            )
            return (injected < 0 ? input.names : input.names.slice(0, injected))
              .map((name) => rules.join(entry.dir, name))
              .filter((target) => input.isDirectory || !sameDirectory(target, resolved))
          })
          .filter((targets) => targets.length > 0)
        if (pending.length === 0) return
        const outcomes = yield* Effect.forEach(pending, (targets) => readFirst(targetEnv, targets, format), {
          concurrency: "unbounded",
        })
        const readable = outcomes.filter(
          (item): item is InstructionDiscovery.File => item instanceof InstructionDiscovery.File,
        )
        if (readable.length === 0) return
        // Publish directly rather than through Session.synthetic to avoid a LocationServiceMap layer cycle.
        yield* bus.publish(SessionEvent.Synthetic, {
          sessionID: input.sessionID,
          text: Instruc"#;
