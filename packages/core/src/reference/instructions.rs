//! Rust counterpart of the TypeScript module `romacode/packages/core/src/reference/instructions.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { Reference } from "../reference.js"
//   import { Instructions } from "../instructions/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub load: String /* () => Effect.Effect<Instructions.List> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeLocationNode({ service: Service, layer, deps: [Reference.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Summary = Schema.Struct({
  name: Schema.String,
  path: Schema.String,
  description: Schema.String.pipe(Schema.optional),
})

const entries = (references: ReadonlyArray<typeof Summary.Type>) =>
  references.flatMap((reference) => [
    "  <reference>",
    `    <name>${reference.name}</name>`,
    `    <path>${reference.path}</path>`,
    ...(reference.description === undefined ? [] : [`    <description>${reference.description}</description>`]),
    "  </reference>",
  ])

const render = (references: ReadonlyArray<typeof Summary.Type>) =>
  [
    "Project references provide additional directories that can be accessed when relevant.",
    "<available_references>",
    ...entries(references),
    "</available_references>",
  ].join("\n")

const update = Instructions.listUpdate<typeof Summary.Type>({
  key: (reference) => reference.name,
  changed: (before, after) => before.path !== after.path || before.description !== after.description,
  entries,
  render,
  text: {
    replaced: "The available project references have changed. This list supersedes the previous reference list.",
    added: "New project references are available in addition to those previously listed:",
    changed:
      "The following project references have changed. Each entry replaces the previously listed reference with the same name:",
    removed: (names) => `The following project references are no longer available and must not be used: ${names}.`,
  },
})





const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const references = yield* Reference.Service

    return Service.of({
      load: Effect.fn("ReferenceInstructions.load")(function* () {
        const available = (yield* references.list())
          .filter((reference) => reference.description !== undefined)
          .map((reference) => ({
            name: reference.name,
            path: reference.path,
            description: reference.description,
          }))
          .toSorted((a, b) => a.name.localeCompare(b.name))
        return Instructions.make<ReadonlyArray<typeof Summary.Type>>({
          key: Instructions.Key.make("core/reference-guidance"),
          codec: Schema.toCodecJson(Schema.Array(Summary)),
          read: Effect.succeed(available.length === 0 ? Instructions.removed : available),
          render: {
            initial: render,
            changed: update,
            removed: () =>
              "Project reference guidance is no longer available. Do not use previously listed references.",
          },
        })
      }),
    })
  }),
)"#;
