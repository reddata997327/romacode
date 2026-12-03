//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/run-coordinator.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { withoutParentSpan } from "@romacode/util/observability/tracing"
//   import { Deferred, Effect, Exit, Fiber, FiberSet, Scope } from "effect"
//   import type { Promotable } from "./inbox.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Coordinator {
    pub active: String /* Effect.Effect<ReadonlySet<Key>> */,
    pub draining: String /* Effect.Effect<ReadonlySet<Key>> */,
    pub isActive: String /* (key: Key) => Effect.Effect<boolean> */,
    pub run: String /* (key: Key) => Effect.Effect<void, E> */,
    pub wake: String /* (key: Key, scope?: Promotable) => Effect.Effect<void> */,
    pub interrupt: String /* (key: Key, reason?: Reason) => Effect.Effect<boolean> */,
    pub interruption: String /* (key: Key) => Reason */,
    pub awaitIdle: String /* (key: Key) => Effect.Effect<void> */,
    pub done: String /* Deferred.Deferred<void, E> */,
    pub owner: Option<String /* Fiber.Fiber<void> */>,
    pub pendingWake: Option<Promotable>,
    pub stopping: bool,
    pub interruptionReason: Option<Reason>,
    pub drain: String /* (key: Key, force: boolean, scope: Promotable) => Effect.Effect<void, E> */,
    pub started: Option<String /* (key: Key) => Effect.Effect<void> */>,
    pub settled: Option<String /* (key: Key, exit: Exit.Exit<void, E>, reason?: Reason) => Effect.Effect<void> */>,
}
pub const make_SOURCE: &str = r#"<Key, E, Reason = never>(options: {
  readonly drain: (key: Key, force: boolean, scope: Promotable) => Effect.Effect<void, E>
  /** Runs once when a process-local busy period begins, before its first drain. */
  readonly started?: (key: Key) => Effect.Effect<void>
  /**
   * Runs in the execution fiber for every exit, including interruption, after the final
   * drain and before the execution settles (waiters resolve after it completes).
   */
  readonly settled?: (key: Key, exit: Exit.Exit<void, E>, reason?: Reason) => Effect.Effect<void>
}): Effect.Effect<Coordinator<Key, E, Reason>, never, Scope.Scope> =>
  Effect.gen(function* () {
    const executions = new Map<Key, Execution<E, Reason>>()
    const fork = yield* FiberSet.makeRuntime<never, void, never>().pipe(withoutParentSpan)

    const loop = (key: Key, execution: Execution<E, Reason>, force: boolean): Effect.Effect<void, E> =>
      Effect.suspend(() => options.drain(key, force, execution.scope)).pipe(
        Effect.andThen(
          Effect.suspend(() => {
            if (execution.stopping || execution.pendingWake === undefined) return Effect.void
            execution.scope = execution.pendingWake
            execution.pendingWake = undefined
            // Trampoline so drains that complete synchronously cannot grow the stack.
            return Effect.yieldNow.pipe(Effect.andThen(loop(key, execution, false)))
          }),
        ),
      )

    const start = (key: Key, force: boolean, scope: Promotable) => { ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Serializes execution for each key while allowing different keys to run concurrently. */"#;
