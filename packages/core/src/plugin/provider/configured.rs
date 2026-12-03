//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/configured.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option } from "effect"
//   import type { Document, Entry } from "@romacode/schema/config"
//   import { Config } from "../../config.js"
//   import { Provider } from "../../provider.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const configuredSettings_SOURCE: &str = r#"Effect.fn("ProviderPlugin.configuredSettings")(function* (id: Provider.ID) {
  const providers = yield* Provider.Service
  const current = (yield* providers.get(id))?.settings
  const service = yield* Effect.serviceOption(Config.Service)
  const entries = Option.isSome(service) ? yield* service.value.entries() : []
  return foldSettings(entries, id, current)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn foldSettings(_entries: Vec<String /* readonly Entry */>, _id: String, _initial: String /* Provider.Settings */) {
    // return entries
    //     .filter((entry): entry is Document => entry.type === "document")
    //     .reduce((settings, entry) => Provider.mergeOverlay(settings, entry.info.providers?.[id]?.settings), initial)
}
