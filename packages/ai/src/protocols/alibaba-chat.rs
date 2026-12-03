//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/alibaba-chat.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Protocol } from "../route/protocol.js"
//   import type { LanguageModelCompatibility, Capabilities } from "../schema/index.js"
//   import { OpenAIChat } from "./openai-chat.js"
//   import { JsonObject, ProviderShared } from "./shared.js"
//   import { cacheControl } from "./utils/cache.js"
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
        CompatibilityItem { maxTokensField: "max_completion_tokens", reasoningField: "reasoning_content", zaiToolStream: "false" },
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
  id: "alibaba-chat",
  body: {
    schema: Schema.Struct({
      ...OpenAIChat.bodyFields,
      enable_thinking: Options.fields.enableThinking,
      thinking_budget: Options.fields.thinkingBudget,
      preserve_thinking: Options.fields.preserveThinking,
      clear_thinking: Options.fields.clearThinking,
      thinking: Options.fields.thinking,
      parallel_tool_calls: Options.fields.parallelToolCalls,
      repetition_penalty: Options.fields.repetitionPenalty,
      top_k: Schema.optional(Schema.Int),
      response_format: Options.fields.responseFormat,
      enable_search: Options.fields.enableSearch,
      search_options: Options.fields.searchOptions,
    }),
    from: Effect.fn("AlibabaChat.fromRequest")(function* (req) {
      const opts = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))(req.providerOptions ?? {})
      return {
        ...(yield* OpenAIChat.fromRequest(req, { cacheControl: cacheControl() })),
        enable_thinking: opts.enableThinking,
        // Alibaba also rejects an explicit budget that is not below `max_completion_tokens`.
        thinking_budget:
          opts.thinkingBudget === undefined
            ? undefined
            : ProviderShared.fitThinkingBudget(opts.thinkingBudget, req.maxTokens),
        preserve_thinking: opts.preserveThinking,
        clear_thinking: opts.clearThinking,
        thinking: opts.thinking,
        tool_stream: opts.toolStream,
        parallel_tool_calls:
          opts ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Options = Schema.Struct({
  reasoningEffort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
  enableThinking: Schema.optional(Schema.Boolean),
  thinkingBudget: Schema.optional(Schema.Int),
  preserveThinking: Schema.optional(Schema.Boolean),
  clearThinking: Schema.optional(Schema.Boolean),
  thinking: Schema.optional(
    Schema.Struct({
      type: ProviderShared.knownString<"adaptive" | "disabled">(),
    }),
  ),
  toolStream: Schema.optional(Schema.Boolean),
  parallelToolCalls: Schema.optional(Schema.Boolean),
  repetitionPenalty: Schema.optional(Schema.Number),
  responseFormat: Schema.optional(
    Schema.Struct({
      type: ProviderShared.knownString<"text" | "json_object" | "json_schema">(),
      json_schema: Schema.optional(JsonObject),
    }),
  ),
  enableSearch: Schema.optional(Schema.Boolean),
  searchOptions: Schema.optional(
    Schema.Struct({
      forced_search: Schema.optional(Schema.Boolean),
      search_strategy: Schema.optional(ProviderShared.knownString<"turbo" | "max" | "agent" | "agent_max">()),
      enable_search_extension: Schema.optional(Schema.Boolean),
    }),
  ),
})"#;
