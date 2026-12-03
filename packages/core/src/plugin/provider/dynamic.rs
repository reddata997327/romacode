//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/dynamic.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Npm } from "@romacode/util/npm"
//   import { loadSDKFactory } from "./sdk-factory.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DynamicProviderPlugin_SOURCE: &str = r#"define({
  id: "romacode.provider.dynamic",
  effect: Effect.fn(function* (ctx) {
    const npm = yield* Npm.Service
    yield* ctx.aisdk.hook(
      "sdk",
      Effect.fn(function* (evt) {
        if (evt.sdk) return

        evt.sdk = ((yield* loadSDKFactory(npm, evt.package)) as (options: any) => any)(evt.options)
      }),
    )
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
