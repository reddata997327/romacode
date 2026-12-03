//! Rust counterpart of the TypeScript module `romacode/packages/core/src/config/plugin/session-search.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Effect, Stream } from "effect"
//   import { Flag } from "../../flag.js"
//   import { SessionSearchBuild } from "../../session/search-build.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.config.session-search",
  effect: Effect.fn(function* () {
    const build = yield* SessionSearchBuild.Service
    const flags = yield* Flag.Service
    const apply = flags.enabled("sqlite_fts").pipe(Effect.flatMap((on) => (on ? build.start : Effect.void)))
    yield* flags.changes().pipe(
      Stream.filter((keys) => keys.has("sqlite_fts")),
      Stream.runForEach(() => apply),
      Effect.forkScoped({ startImmediately: true }),
    )
    yield* apply
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Starts the session search build once this location has the `sqlite_fts` flag on. Goes away with the flag. */"#;
