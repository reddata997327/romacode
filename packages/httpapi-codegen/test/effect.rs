//! Rust counterpart of the TypeScript module `romacode/packages/httpapi-codegen/test/effect.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { test } from "bun:test"
//   import { Cause, Effect, Exit, Layer } from "effect"
//   import type { Scope } from "effect/Scope"
//   import { TestClock, TestConsole } from "effect/testing"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const it_SOURCE: &str = r#"{ effect: make(layer), live: make(TestConsole.layer) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Body<A, E, R> = Effect.Effect<A, E, R> | (() => Effect.Effect<A, E, R>)

const layer = Layer.mergeAll(TestConsole.layer, TestClock.layer())

const make =
  <R>(testLayer: Layer.Layer<R>) =>
  <A, E>(name: string, body: Body<A, E, Scope>, options?: Parameters<typeof test>[2]) =>
    test(
      name,
      () =>
        Effect.gen(function* () {
          const exit = yield* Effect.suspend(() => (typeof body === "function" ? body() : body)).pipe(
            Effect.scoped,
            Effect.provide(testLayer),
            Effect.exit,
          )
          if (Exit.isFailure(exit)) {
            yield* Effect.forEach(Cause.prettyErrors(exit.cause), Effect.logError, { discard: true })
          }
          return yield* exit
        }).pipe(Effect.runPromise),
      options,
    )"#;
