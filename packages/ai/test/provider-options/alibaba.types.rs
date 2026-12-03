//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/alibaba.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { Alibaba } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const provider = Alibaba.configure({ region: "ap-southeast-1" })
Alibaba.configure({ baseURL: "https://gateway.example/v1" })
Alibaba.configure({ region: "eu-central-1", workspaceID: "llm-workspace" })
ai.request({
  model: provider.chat("qwen3.8-max"),
  prompt: "Hello",
  providerOptions: { reasoningEffort: "future", enableThinking: true, preserveThinking: false, toolStream: true },
})
ai.request({
  model: provider.messages("qwen3.8-max"),
  prompt: "Hello",
  providerOptions: { effort: "xhigh", thinking: { type: "enabled" } },
})
ai.request({
  model: provider.messages("qwen3.7-plus"),
  prompt: "Hello",
  providerOptions: { thinking: { type: "enabled", budgetTokens: 512 } },
})
ai.request({
  model: provider.responses("qwen3.8-max"),
  prompt: "Hello",
  providerOptions: { reasoningEffort: "low", enableThinking: true, store: true, previousResponseId: "resp_previous" },
})
// @ts-expect-error Region or complete base URL is required.
Alibaba.configure({ apiKey: "fixture" })
ai.request({
  model: provider.chat("qwen3.8-max"),
  prompt: "Hello",
  // @ts-expect-error Thinking toggle is a boolean.
  providerOptions: { enableThinking: "true" },
})
ai.request({
  model: provider.messages("qwen3.8-max"),
  prompt: "Hello",
  // @ts-expect-error Messages uses effort.
  providerOptions: { reasoningEffort: "high" },
})
ai.request({
  model: provider.responses("qwen3.8-max"),
  prompt: "Hello",
  // @ts-expect-error Responses does not use Chat thinking budgets.
  providerOptions: { thinkingBudget: 512 },
})"#;
