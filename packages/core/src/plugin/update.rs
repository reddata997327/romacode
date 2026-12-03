//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/update.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Exit, Layer, Option, PubSub, Stream } from "effect"
//   import { Npm } from "@romacode/util/npm"
//   import { EffectFlock } from "@romacode/util/effect-flock"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { KeyedMutex } from "../effect/keyed-mutex.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const interval_SOURCE: &str = r#"24 * 60 * 60 * 1_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub check: String /* (target: string, options?: { readonly refresh?: boolean }) => Effect.Effect<boolean> */,
    pub update: String /* (target: string) => Effect.Effect<void, Npm.InstallFailedError | EffectFlock.LockError> */,
    pub changes: String /* () => Stream.Stream<Change> */,
    pub intervals: String /* () => Stream.Stream<number> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Npm.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** How often package plugins are checked for newer versions. */
interface Change {
  readonly target: string
  readonly outdated: boolean
  readonly updating: boolean
}





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const npm = yield* Npm.Service
    const locks = KeyedMutex.makeUnsafe<string>()
    // A result stays fresh until its interval ends, however late in the interval it was checked. A fixed age from the
    // check would still be fresh when the next interval starts, skipping that interval's check.
    const status = new Map<string, { readonly outdated: boolean; readonly cycle: number }>()
    const changes = yield* PubSub.unbounded<Change>()
    const intervals = yield* PubSub.unbounded<number>()
    let cycle = 0
    if (npm !== Npm.unsupportedService) {
      yield* Effect.sleep(interval).pipe(
        Effect.andThen(Effect.suspend(() => PubSub.publish(intervals, ++cycle))),
        Effect.forever,
        Effect.forkScoped,
      )
    }

    return Service.of({
      check: (target, options) =>
        locks.withLock(target)(
          Effect.gen(function* () {
            const checking = cycle
            const previous = status.get(target)
            if (!options?.refresh && previous?.cycle === checking) return previous.outdated
            const outdated = yield* npm.check(target).pipe(
              Effect.tapCause((cause) => Effect.logWarning("failed to check plugin update", { target, cause })),
              Effect.option,
            )
            const value = Option.getOrElse(outdated, () => previous?.outdated ?? false)
            status.set(target, { outdated: value, cycle: checking })
            if ((previous?.outdated ?? false) !== value)
              yield* PubSub.publish(changes, { target, outdated: value, updating: false })
            return value
          }),
        ),
      // Serialize per target so a concurrent update cannot clear the in-progress flag of another still running.
      update: (target) =>
        locks.withLock(target)(
          Effect.gen(function* () {
            const outdated = status.get(target)?.outdated ?? false
            yield* PubSub.publish(changes, { target, outdated, updating: true })
            yield* npm.update(target).pipe(
              Effect.tap(() => Effect.sync(() => status.delete(target))),
              Effect.onExit((exit) =>
                PubSub.publish(changes, {
                  target,
                  outdated: Exit.isSuccess(exit) ? false : outdated,
                  updating: false,
                }),
              ),
            )
          }),
        ),
      changes: () => Stream.fromPubSub(changes),
      intervals: () => Stream.fromPubSub(intervals),
    })
  }),
)"#;
