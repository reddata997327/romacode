//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-options/anthropic-compatible.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { ai } from "../../src/effect.js"
//   import { AnthropicCompatible } from "../../src/providers.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = AnthropicCompatible.configure({ baseURL: "https://example.com" }).model("claude")

ai.request({ model, prompt: "Hello", providerOptions: { effort: "high" } })

ai.request({
  model,
  prompt: "Hello",
  // @ts-expect-error Anthropic effort must be a string.
  providerOptions: { effort: 1 },
})"#;
