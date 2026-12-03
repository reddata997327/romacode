//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/continuation-scenarios.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const basicContinuation: Vec<&str> = vec!["system", "user-text", "assistant-text", "user-follow-up"];
pub const toolContinuation: Vec<&str> = vec!["tool-call", "tool-result"];
pub const reasoningContinuation: Vec<&str> = vec!["assistant-reasoning", "encrypted-reasoning"];
pub const mediaContinuation: Vec<&str> = vec!["user-image"];
pub const maximalContinuation_SOURCE: &str = r#"[
  ...basicContinuation,
  ...toolContinuation,
  ...reasoningContinuation,
  ...mediaContinuation,
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ContinuationFeature = String /* (typeof maximalContinuation)[number] */; // original: type ContinuationFeature = (typeof maximalContinuation)[number]
pub const nativeOpenAIResponsesContinuation_SOURCE: &str = r#"[
  ...basicContinuation,
  ...toolContinuation,
  "encrypted-reasoning",
  ...mediaContinuation,
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const nativeAnthropicMessagesContinuation_SOURCE: &str = r#"[
  ...basicContinuation,
  ...toolContinuation,
  "assistant-reasoning",
  ...mediaContinuation,
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const continuationTool_SOURCE: &str = r#"ToolDefinition.make({
  name: "get_weather",
  description: "Get current weather for a city.",
  inputSchema: {
    type: "object",
    properties: { city: { type: "string" } },
    required: ["city"],
    additionalProperties: false,
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn continuationRequest(_input______readonly_model__LanguageModel___readonly_features__ReadonlyArray_ContinuationFeature____readonly_image___string__: String) {
    // const features = new Set(input.features)
    //   const messages = []
    //   const firstUser: Array<UserMessage["content"][number]> = []
    //   const firstAssistant: Array<AssistantMessage["content"][number]> = []
    //
    //   if (features.has("user-text")) firstUser.push({ type: "text", text: "What is shown here?" })
    //   if (features.has("user-image"))
    //     firstUser.push({ type: "media", media: Media.base64(input.image ?? "AAECAw==", "image/png") })
    //   if (firstUser.length > 0) messages.push(Message.user(firstUser))
    //
    //   if (features.has("assistant-reasoning"))
    //     firstAssistant.push({
    //       type: "reasoning",
    //       text: "I inspected the previous turn.",
    //       providerMetadata: { anthropic: { signature: "sig_continuation_1" } },
    //     })
    //   if (features.has("encrypted-reasoning"))
    //     firstAssistant.push({
    //       type: "reasoning",
    //       text: "I inspected the previous turn.",
    //       providerMetadata: {
    //         openai: {
    //           itemId: "rs_continuation_1",
    //           reasoningEncryptedContent: "encrypted-continuation-state",
    //         },
    //       },
    //     })
    //   if (features.has("assistant-text")) firstAssistant.push({ type: "text", text: "It shows a small test image." })
    //   if (firstAssistant.length > 0) messages.push(Message.assistant(firstAssistant))
    //
    //   if (features.has("tool-call")) {
    //     messages.push(Message.user("Check the weather in Paris before continuing."))
    //     messages.push(
    //       Message.assistant([ToolCallPart.make({ id: "call_weather_1", name: "get_weather", input: { city: "Paris" } })]),
    //     )
    //   }
    //   if (features.has("tool-result")) {
    //     messages.push(
    //       Message.tool(ToolResultPart.make({ id: "call_weather_1", name: "get_weather", result: { temperature: 22 } })),
    //     )
    //     if (features.has("assistant-text")) messages.push(Message.assistant("Paris is 22 degrees."))
    //   }
    //   if (features.has("user-follow-up"))
    //     messages.push(Message.user("Continue from this conversation in one short sentence."))
    //
    //   return ai.request({
    //     model: input.model,
    //     system: features.has("system") ? "You are concise. Continue from the provided history." : undefined,
    //     messages,
    //     tools: features.has("tool-call") ? [continuationTool] : [],
    //     cache: "none",
    //     providerOptions: features.has("encrypted-reasoning")
    //       ? { store: false, include: ["reasoning.encrypted_content"], reasoningSummary: "auto" }
    //       : undefined,
    //     maxTokens: 80,
    //     temperature: 0,
    //   })
}
