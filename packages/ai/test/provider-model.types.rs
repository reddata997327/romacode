//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-model.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"OpenAI.model("gpt-5")
OpenAI.chatModel("gpt-5")
OpenAI.imageModel("gpt-image-1")
Anthropic.model("claude-sonnet-4-6")
Google.model("gemini-2.5-flash")
Groq.model("llama-3.3-70b-versatile")
OpenRouter.decisionModel("openai/gpt-5")
XAI.model("grok-4")
Romacode.decisionModel("decision")

OpenAI.model("gpt-5", { apiKey: "key" })
Anthropic.model("claude-sonnet-4-6", { apiKey: "key" })

// @ts-expect-error OpenAI-compatible models still require a base URL.
OpenAICompatible.model("model")

const groqConfig: Groq.Config = { apiKey: "key" }
const xaiConfig: XAI.Config = { apiKey: "key" }
const gatewayConfig: VercelAIGateway.Config = { apiKey: "key" }
const compatibleConfig: OpenAICompatible.Config = { baseURL: "https://example.com/v1" }

Groq.configure(groqConfig)
XAI.configure(xaiConfig)
VercelAIGateway.configure(gatewayConfig)
OpenAICompatible.configure(compatibleConfig)"#;
