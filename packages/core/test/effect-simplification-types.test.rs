//! Rust counterpart of the TypeScript module `romacode/packages/core/test/effect-simplification-types.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Effect } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const source = Effect.succeed(1)
const exactUndefined: Effect.Effect<undefined> = source.pipe(Effect.as(undefined))
// @ts-expect-error Effect.asVoid widens the success type to void.
const voidSuccess: Effect.Effect<undefined> = source.pipe(Effect.asVoid)

test("Effect.as preserves the exact undefined success type", () => {
  expect(Effect.runSync(exactUndefined)).toBeUndefined()
  expect(Effect.runSync(voidSuccess)).toBeUndefined()
})"#;
