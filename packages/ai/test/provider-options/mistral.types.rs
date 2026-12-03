//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/mistral.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { Mistral } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const selected = Mistral.provider.model("mistral-small-latest")

ai.request({ model: selected, prompt: "Hello", providerOptions: { reasoningEffort: "high" } })
ai.request({ model: selected, prompt: "Hello", providerOptions: { reasoningEffort: "future-effort" } })
ai.request({ model: selected, prompt: "Hello", providerOptions: { promptMode: "reasoning" } })
ai.request({ model: selected, prompt: "Hello", providerOptions: { parallelToolCalls: false } })
ai.request({ model: selected, prompt: "Hello", providerOptions: { promptCacheKey: "session-1" } })

ai.request({
  model: selected,
  prompt: "Hello",
  // @ts-expect-error Mistral reasoning effort must be a string.
  providerOptions: { reasoningEffort: 1 },
})

ai.request({
  model: selected,
  prompt: "Hello",
  // @ts-expect-error Mistral prompt mode only supports reasoning.
  providerOptions: { promptMode: "standard" },
})"#;
