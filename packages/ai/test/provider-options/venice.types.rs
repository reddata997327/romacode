//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/venice.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { Venice } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"ai.request({
  model: Venice.chat("qwen3-6-27b"),
  prompt: "Hello",
  providerOptions: {
    reasoningEffort: "high",
    reasoning: { summary: "concise" },
    veniceParameters: { includeVeniceSystemPrompt: false },
  },
})
ai.request({
  model: Venice.configure({ providerOptions: { reasoningEffort: "future-effort" } }).model("future-model"),
  prompt: "Hello",
  providerOptions: {
    reasoning: { enabled: false },
    promptCacheRetention: "future-retention",
    parallelToolCalls: false,
  },
})
ai.request({
  model: Venice.chat("qwen3-6-27b"),
  prompt: "Hello",
  // @ts-expect-error Thinking toggles are boolean.
  providerOptions: { reasoning: { enabled: "false" } },
})
ai.request({
  model: Venice.chat("qwen3-6-27b"),
  prompt: "Hello",
  // @ts-expect-error Venice uses nested reasoning, not Anthropic thinking controls.
  providerOptions: { thinking: { type: "disabled" } },
})
ai.request({
  model: Venice.chat("qwen3-6-27b"),
  prompt: "Hello",
  // @ts-expect-error Venice's system-prompt toggle is boolean.
  providerOptions: { veniceParameters: { includeVeniceSystemPrompt: "false" } },
})"#;
