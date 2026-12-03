//! Rust counterpart of the TypeScript module `romacode/packages/core/src/config/plugin/entry-observer.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { EventDomain } from "@romacode/plugin/effect/event"
//   import type { Entry } from "@romacode/schema/config"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Effect, PubSub, Stream } from "effect"
//   import path from "path"
//   import { isDeepStrictEqual } from "node:util"
//   import { Config } from "../../config.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const observe_SOURCE: &str = r#"Effect.fnUntraced(function* (
  config: Config.Interface,
  event: EventDomain,
  reload: Effect.Effect<void>,
  select?: (entries: readonly Entry[]) => unknown,
) {
  const loaded = { entries: yield* config.entries() }
  const refresh = Effect.gen(function* () {
    const entries = yield* config.entries()
    const changed = !select || !isDeepStrictEqual(select(loaded.entries), select(entries))
    loaded.entries = entries
    if (changed) yield* reload
  })
  yield* event.subscribe({ types: ["config.updated"] }).pipe(
    Stream.runForEach(() => refresh),
    Effect.forkScoped({ startImmediately: true }),
  )
  // Close the race between the first read and establishing the subscription.
  loaded.entries = yield* config.entries()
  return loaded
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const observeSources_SOURCE: &str = r#"Effect.fnUntraced(function* <A>(input: {
  readonly config: Config.Interface
  readonly event: EventDomain
  readonly directories: readonly string[]
  readonly load: () => Effect.Effect<A[]>
  readonly reload: Effect.Effect<void>
}) {
  const config = input.config
  const loaded = { documents: [] as A[] }
  const reload = input.load().pipe(
    Effect.tap((documents) => Effect.sync(() => (loaded.documents = documents))),
    Effect.andThen(input.reload),
  )
  // One trigger feed serializes reloads and shares one debounce window"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn isDirectorySource(_entries: Vec<String /* readonly Entry */>, _file: String, _names: Vec<String /* readonly string */>) {
    // return entries.some(
    //     (entry) => entry.type === "directory" && names.some((name) => FSUtil.contains(path.join(entry.path, name), file)),
    //   )
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Loads documents from config entries and reloads them when config is updated or a file changes
 * under one of `directories` in a config directory.
 */

  // subscribing before the initial scan means updates racing the scan still
  // trigger a rebuild. Each source is subscribed eagerly on its own fiber
  // (Stream.merge and Stream.debounce both open upstream a fiber hop later)
  // so no update slips through while the debounce starts its pull.
  const changes = yield* PubSub.sliding<void>(1)
  const notify = () => PubSub.publish(changes, undefined)
  yield* config.changes().pipe(
    Stream.filterEffect((update) =>
      Effect.map(config.entries(), (entries) => isDirectorySource(entries, update.path, input.directories)),
    ),
    Stream.runForEach(notify),
    Effect.forkScoped({ startImmediately: true }),
  )
  yield* input.event
    .subscribe({ types: ["config.updated"] })
    .pipe(Stream.runForEach(notify), Effect.forkScoped({ startImmediately: true }))
  const updates = yield* PubSub.subscribe(changes)
  yield* Stream.fromSubscription(updates).pipe(
    Stream.debounce("100 millis"),
    Stream.runForEach(() => reload),
    Effect.forkScoped({ startImmediately: true }),
  )
  loaded.documents = yield* input.load()
  return loaded
})

// Matches anything at or under <root>/<name> for a config directory. No file-suffix
// check: directory-level events such as renames carry no per-file paths."#;
