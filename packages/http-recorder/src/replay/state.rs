//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/src/replay/state.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Exit, HashSet, Ref, Scope, SynchronizedRef } from "effect"
//   import type { Interaction } from "../cassette/model.js"
//   import type { CassetteNotFoundError, Interface, InvalidCassetteError } from "../cassette/store.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const resolveAutoMode_SOURCE: &str = r#"(
  cassette: Interface,
  name: string,
): Effect.Effect<"record" | "replay" | "passthrough"> =>
  Effect.gen(function* () {
    if (isCI()) return "replay"
    return (yield* cassette.exists(name)) ? "replay" : "record"
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReplayState {
    pub claim: String /* <E>( */,
    pub validate: String /* (interaction: T | undefined, index: number, interactions: ReadonlyArray<T>) => Effect.Effect<void, E>, */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReplayPoolState {
    pub claim: String /* <E>( */,
    pub select: String /* (interactions: ReadonlyArray<T>, used: HashSet.HashSet<number>) => Effect.Effect<number, E>, */,
}
pub const makeReplayPoolState_SOURCE: &str = r#"<T>(
  cassette: Interface,
  name: string,
  project: (interactions: ReadonlyArray<Interaction>) => ReadonlyArray<T>,
): Effect.Effect<ReplayPoolState<T>, never, Scope.Scope> =>
  Effect.gen(function* () {
    const load = yield* Effect.cached(cassette.read(name).pipe(Effect.map(project)))
    const claimed = yield* SynchronizedRef.make(HashSet.empty<number>())
    const attempted = yield* Ref.make(false)
    yield* Effect.addFinalizer((exit) =>
      Exit.isFailure(exit)
        ? Effect.void
        : Effect.gen(function* () {
            const used = yield* SynchronizedRef.get(claimed)
            if (HashSet.isEmpty(used) && (yield* Ref.get(attempted))) return yield* Effect.void
            const interactions = yield* load.pipe(
              Effect.catchTag("CassetteNotFoundError", () => Effect.succeed([] as ReadonlyArray<T>)),
              Effect.orDie,
            )
            if (HashSet.size(used) < interactions.length)
              return yield* Effect.die(
                new Error(
                  `Unused recorded interactions in ${name}: used ${HashSet.size(used)} of ${interactions.length}`,
                ),
              )
            return yield* Effect.void
          }),
    )
    return {
      claim: (select) =>
        Ref.set(attempted, true).pipe(
          Effect.andThen(load),
          Effect.flatMap((interactions) =>
            SynchronizedRef.modifyEffect(claimed, (used) =>
              Effect.gen(function* () {
                const index ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const makeReplayState_SOURCE: &str = r#"<T>(
  cassette: Interface,
  name: string,
  project: (interactions: ReadonlyArray<Interaction>) => ReadonlyArray<T>,
): Effect.Effect<ReplayState<T>, never, Scope.Scope> =>
  makeReplayPoolState(cassette, name, project).pipe(
    Effect.map((pool) => ({
      claim: (validate) =>
        pool.claim((interactions, used) => {
          const index = HashSet.size(used)
          return validate(interactions[index], index, interactions).pipe(Effect.as(index))
        }),
    })),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const isCI = () => {
  const value = process.env.CI
  return value !== undefined && value !== "" && value !== "false" && value !== "0"
}"#;
