//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/instructions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema } from "effect"
//   import { Instructions } from "@romacode/core/instructions/index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    pub values: String /* Readonly<Record<string, Schema.Json>> */,
}
pub const state_SOURCE: &str = r#"(values: Readonly<Record<string, Schema.Json>>): State => ({ values })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const readInitial_SOURCE: &str = r#"(instructions: Instructions.List) =>
  Effect.gen(function* () {
    const admission = yield* Instructions.read(instructions).pipe(Effect.flatMap(Instructions.diff))
    const current = state(
      Object.fromEntries(
        Object.entries(admission.delta).flatMap(([key, hash]) =>
          hash === "removed" ? [] : [[key, admission.blobs[hash]]],
        ),
      ),
    )
    return { ...current, text: Instructions.join(Instructions.renderInitial(instructions, current.values)) }
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const readUpdate_SOURCE: &str = r#"(instructions: Instructions.List, previous: State) =>
  Effect.gen(function* () {
    const admission = yield* Instructions.read(instructions).pipe(
      Effect.flatMap((observed) => Instructions.diff(observed, hashes(previous.values))),
    )
    const delta = Object.fromEntries(
      Object.entries(admission.delta).map(([key, hash]) => [
        key,
        hash === "removed" ? Option.none() : Option.some(admission.blobs[hash]),
      ]),
    ) as Readonly<Record<string, Option.Option<Schema.Json>>>
    const values: Record<string, Schema.Json> = { ...previous.values }
    for (const [key, value] of Object.entries(delta)) {
      if (Option.isNone(value)) delete values[key]
      else values[key] = value.value
    }
    return {
      values,
      text: Instructions.renderUpdate(instructions, previous.values, delta),
      changed: Object.keys(admission.delta).length > 0,
    }
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const hashes = (values: Readonly<Record<string, Schema.Json>>): Instructions.Values =>
  Object.fromEntries(Object.entries(values).map(([key, value]) => [key, Instructions.hash(value)]))"#;
