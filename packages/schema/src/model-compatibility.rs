//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/model-compatibility.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema, Struct } from "effect"
//   import { optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type ReasoningField = String /* "reasoning" | "reasoning_content" | "reasoning_text" | (string & {}) */; // original: type ReasoningField = "reasoning" | "reasoning_content" | "reasoning_text" | (string & {})
pub const ReasoningField_SOURCE: &str = r#"Schema.Union([
  Schema.Literals(["reasoning", "reasoning_content", "reasoning_text"]),
  Schema.String,
]).annotate({ identifier: "Model.ReasoningField" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MaxTokensField_SOURCE: &str = r#"Schema.Literals(["max_completion_tokens", "max_tokens"]).annotate({
  identifier: "Model.MaxTokensField",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MaxTokensField = String /* typeof MaxTokensField.Type */; // original: type MaxTokensField = typeof MaxTokensField.Type
pub const MediaInput_SOURCE: &str = r#"Schema.Literals(["assets", "state", "root"]).annotate({
  identifier: "Model.MediaInput",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type MediaInput = String /* typeof MediaInput.Type */; // original: type MediaInput = typeof MediaInput.Type
pub const CacheFormat_SOURCE: &str = r#"Schema.Literals(["anthropic", "alibaba"]).annotate({ identifier: "Model.CacheFormat" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type CacheFormat = String /* typeof CacheFormat.Type */; // original: type CacheFormat = typeof CacheFormat.Type
pub type Compatibility = String; // original interface had only unsupported members
pub const Compatibility_SOURCE: &str = r#"Schema.Struct({
  /** OpenAI Chat: assistant-message field that carries reasoning. Unset uses the streamed field, else `reasoning_content`. */
  reasoningField: ReasoningField.pipe(optional),
  /** OpenAI Chat: send the reasoning field on every prior assistant message, even when empty. */
  requireReasoning: Schema.Boolean.pipe(optional),
  /** OpenAI Chat: body field for the output token limit. Unset detects it from the provider. */
  maxTokensField: MaxTokensField.pipe(optional),
  /** OpenAI Chat: fail a stream that ends without `finish_reason`. Defaults to true. */
  requireFinishReason: Schema.Boolean.pipe(optional),
  /** OpenAI Chat: insert an assistant message between a tool result and the next user message. */
  requireAssistantAfterTool: Schema.Boolean.pipe(optional),
  /** OpenAI Chat, OpenAI Responses and Mistral: whether the endpoint accepts `prompt_cache_key`. */
  supportsPromptCacheKey: Schema.Boolean.pipe(optional),
  /** OpenAI Chat: request usage in the stream with `stream_options.include_usage`. Defaults to true. */
  streamUsage: Schema.Boolean.pipe(optional),
  /** Prompt-cache marker syntax the endpoint accepts. Overrides the route default"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ProviderCompatibility = String; // original interface had only unsupported members
pub const ProviderCompatibility_SOURCE: &str = r#"Schema.Struct(
  Struct.omit(Compatibility.fields, ["supportsThinkingBlockBinding", "supportsEffortUpdates", "supportsSystemUpdates"]),
).annotate({ identifier: "Provider.Compatibility" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Shared by model and provider schemas; kept separate because model.ts imports provider.ts.
/** Where a System One decision host reads media, from models.dev `compatibility.media_input`. */

 both send `cache_control`, and `alibaba` skips tool definitions. */
  cacheFormat: CacheFormat.pipe(optional),
  /** Anthropic Messages and Bedrock Converse: supports Anthropic's thinking-prefix mismatch controls. Overrides model-ID detection. */
  supportsThinkingBlockBinding: Schema.Boolean.pipe(optional),
  /** Anthropic Messages and OpenAI Responses: supports per-message effort updates. Overrides model-ID detection. */
  supportsEffortUpdates: Schema.Boolean.pipe(optional),
  /** Anthropic Messages: accepts system messages mid-conversation. Overrides model-ID detection. */
  supportsSystemUpdates: Schema.Boolean.pipe(optional),
  /** System One: where the decision host reads media. Unset keeps the route default. */
  mediaInput: MediaInput.pipe(optional),
}).annotate({ identifier: "Model.Compatibility" })

// Provider defaults inherited by its models. Model-version features stay model-only."#;
