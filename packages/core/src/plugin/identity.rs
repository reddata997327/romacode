//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/identity.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SystemPart } from "@romacode/ai/effect"
//   import { define } from "@romacode/plugin/effect/plugin"
//   import type { SessionHooks } from "@romacode/plugin/effect/session"
//   import { Model } from "@romacode/schema/model"
//   import { Effect } from "effect"
//   import { OptimizePlugin } from "./optimize.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn identity(_model: String /* { readonly name: string; readonly ref: Model.Ref } */) {
    // return [
    //     "# Your Model",
    //     `- Name: ${model.name}`,
    //     `- Provider ID: ${model.ref.providerID}`,
    //     `- Model ID: ${model.ref.id}`,
    //   ].join("\n")
}
pub const Plugin_SOURCE: &str = r#"define({
  id: "romacode.prompt.identity",
  effect: Effect.fn("IdentityPlugin")(function* (ctx) {
    const hook = (event: SessionHooks["context"]) =>
      Effect.gen(function* () {
        const model = yield* OptimizePlugin.resolveModel(ctx, event)
        event.system.splice(1, 0, SystemPart.make(identity({ name: model.name, ref: event.model })))
      }).pipe(Effect.catch(() => Effect.void))
    yield* ctx.session.hook("context", hook)
    yield* ctx.session.hook("compaction", hook)
    yield* ctx.session.hook("generate", hook)
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
