//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/zai-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Protocol } from "../route/protocol.js"
//   import type { LanguageModelCompatibility, LLMRequest, Capabilities } from "../schema/index.js"
//   import { OpenAIChat } from "./openai-chat.js"
//   import { ProviderShared } from "./shared.js"
//   import { OpenResponsesOptions } from "./utils/open-responses-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ReasoningEffort = String /* OpenResponsesOptions.ReasoningEffort */; // original: type ReasoningEffort = OpenResponsesOptions.ReasoningEffort
pub type OptionsInput = String /* typeof Options.Type */; // original: type OptionsInput = typeof Options.Type
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompatibilityItem {
    pub maxTokensField: String,
    pub reasoningField: String,
    pub zaiToolStream: String,
}

pub fn compatibility() -> Vec<CompatibilityItem> {
    vec![
        CompatibilityItem { maxTokensField: "max_tokens", reasoningField: "reasoning_content", zaiToolStream: "false" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CapabilitiesItem {
    pub tools: String,
}

pub fn capabilities() -> Vec<CapabilitiesItem> {
    vec![
        CapabilitiesItem { tools: "{\"strict\": false}" },
    ]
}
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: "zai-chat",
  body: { schema: Body, from: fromRequest },
  stream: OpenAIChat.protocol.stream,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Options = Schema.Struct({
  reasoningEffort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
  thinking: Schema.optional(
    Schema.Struct({
      type: Schema.optional(ProviderShared.knownString<"enabled" | "disabled">()),
      /** False retains historical reasoning; omission preserves the endpoint's default. */
      clear_thinking: Schema.optional(Schema.Boolean),
    }),
  ),
  toolStream: Schema.optional(Schema.Boolean),
  doSample: Schema.optional(Schema.Boolean),
  responseFormat: Schema.optional(Schema.Struct({ type: ProviderShared.knownString<"text" | "json_object">() })),
  requestID: Schema.optional(Schema.String),
  userID: Schema.optional(Schema.String),
})
const Body = Schema.Struct({
  ...OpenAIChat.bodyFields,
  thinking: Options.fields.thinking,
  do_sample: Options.fields.doSample,
  response_format: Options.fields.responseFormat,
  request_id: Options.fields.requestID,
  user_id: Options.fields.userID,
})

// Tool streaming was introduced in GLM-4.6; later versions inherit support.
const supportsToolStreaming = (modelID: string) => {
  const match = /(?:^|\/)glm-(\d+)(?:\.(\d+))?(?:-|$)/i.exec(modelID)
  return match !== null && (Number(match[1]) > 4 || (Number(match[1]) === 4 && Number(match[2] ?? 0) >= 6))
}

const fromRequest = Effect.fn("ZAIChat.fromRequest")(function* (request: LLMRequest) {
  const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))(request.providerOptions ?? {})
  const body = yield* OpenAIChat.protocol.body.from(request)
  return {
    ...body,
    thinking: options.thinking,
    tool_stream:
      options.toolStream ?? (body.tools?.length && supportsToolStreaming(request.model.id) ? true : undefined),
    do_sample: options.doSample,
    response_format: options.responseFormat,
    request_id: options.requestID,
    user_id: options.userID,
  }
})"#;
