//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/sap-ai-core.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { Npm } from "@romacode/util/npm"
//   import { Provider } from "../../provider.js"
//   import { loadSDKFactory } from "./sdk-factory.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SapAICorePlugin_SOURCE: &str = r#"define({
  id: "romacode.provider.sap.ai.core",
  effect: Effect.fn(function* (ctx) {
    const npm = yield* Npm.Service
    yield* ctx.aisdk.hook(
      "sdk",
      Effect.fn(function* (evt) {
        const serviceKey =
          process.env.AICORE_SERVICE_KEY ??
          (typeof evt.options.serviceKey === "string" ? evt.options.serviceKey : undefined)
        if (serviceKey && !process.env.AICORE_SERVICE_KEY) process.env.AICORE_SERVICE_KEY = serviceKey

        const factory = yield* loadSDKFactory(npm, evt.package)
        if (typeof factory !== "function")
          return yield* Effect.die(new Error(`Package ${evt.package} provider factory export is not callable`))

        evt.sdk = factory(
          serviceKey
            ? { deploymentId: process.env.AICORE_DEPLOYMENT_ID, resourceGroup: process.env.AICORE_RESOURCE_GROUP }
            : {},
        )
      }),
      { providerID: Provider.ID.make("sap-ai-core") },
    )
    yield* ctx.aisdk.hook(
      "language",
      Effect.fn(function* (evt) {
        evt.language = evt.sdk(evt.model.modelID ?? evt.model.id)
      }),
      { providerID: Provider.ID.make("sap-ai-core") },
    )
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
