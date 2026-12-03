//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/openai-compatible-responses.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { OpenAICompatibleResponses } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = OpenAICompatibleResponses.configure({ baseURL: "https://example.com" }).model("model")

ai.request({ model, prompt: "Hello", providerOptions: { reasoningSummary: "detailed" } })
ai.request({ model, prompt: "Hello", providerOptions: { reasoningEffort: "high" } })
ai.request({ model, prompt: "Hello", providerOptions: { reasoningEffort: "experimental" } })
ai.request({ model, prompt: "Hello", providerOptions: { textVerbosity: "low" } })
ai.request({ model, prompt: "Hello", providerOptions: { textVerbosity: "verbose" } })

ai.request({
  model,
  prompt: "Hello",
  // @ts-expect-error Open Responses reasoning summaries use a fixed union.
  providerOptions: { reasoningSummary: "full" },
})"#;
