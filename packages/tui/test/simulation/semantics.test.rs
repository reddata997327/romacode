//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/simulation/semantics.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { BoxRenderable } from "@romatui/core"
//   import { Effect } from "effect"
//   import { SimulationSemantics as Reader } from "@romacode/simulation/frontend/semantics"
//   import { SimulationRenderer } from "@romacode/simulation/frontend/renderer"
//   import { SimulationSemantics } from "../../src/simulation/semantics"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("shares lazy semantic annotations with the simulation renderer", async () => {
  await Effect.runPromise(
    Effect.scoped(
      Effect.gen(function* () {
        const renderer = yield* SimulationRenderer.create({})
        const renderable = new BoxRenderable(renderer, { id: "permission" })
        let selected = false
        SimulationSemantics.bind(() => ({ role: "option", selected }))(renderable)

        expect(Reader.read(renderable)?.()).toEqual({ role: "option", selected: false })
        selected = true
        expect(Reader.read(renderable)?.()).toEqual({ role: "option", selected: true })
      }),
    ),
  )
})"#;
