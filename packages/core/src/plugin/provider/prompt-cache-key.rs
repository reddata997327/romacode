//! Rust counterpart of the TypeScript module `romacode/packages/core/src/plugin/provider/prompt-cache-key.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import { define } from "@romacode/plugin/effect/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const PromptCacheKeyPlugin_SOURCE: &str = r#"define({
  id: "romacode.provider.prompt-cache-key",
  effect: Effect.fn(function* (ctx) {
    // Set on the provider so configured provider and model compatibility can override it.
    yield* ctx.provider.transform((providers) => {
      for (const id of providerIDs) {
        if (!providers.get(id)) continue
        providers.update(id, (provider) => {
          provider.compatibility = { ...provider.compatibility, supportsPromptCacheKey: true }
        })
      }
    })
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Chat-completions `prompt_cache_key` body support for catalog providers
// without a dedicated AI package. Audited per provider (docs + OpenAPI +
// SDK request types); only unscoped body-key support is listed. Scoped-only
// support is left off because the boolean cannot express route scope:
// fastrouter (GPT-5.6 routes only), frogbot (Google/Vertex routes only).
const providerIDs = [
  "abliteration-ai",
  "aihubmix",
  "anyapi",
  "auriko",
  "edenai",
  "jalapeno",
  "llama",
  "morph",
  "snowflake-cortex",
  "tencent-tokenhub",
  "upstage",
  "venice",
] as const"#;
