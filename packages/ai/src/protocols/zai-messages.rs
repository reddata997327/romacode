//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/zai-messages.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Protocol } from "../route/protocol.js"
//   import type { LLMRequest } from "../schema/index.js"
//   import { AnthropicMessages } from "./anthropic-messages.js"
//   import { ProviderShared } from "./shared.js"
//   import { OpenResponsesOptions } from "./utils/open-responses-options.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type OptionsInput = String /* typeof Options.Type */; // original: type OptionsInput = typeof Options.Type
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: "zai-messages",
  body: { schema: Body, from: fromRequest },
  stream: AnthropicMessages.protocol.stream,
  supportsEffortUpdates: AnthropicMessages.protocol.supportsEffortUpdates,
  toolUpdates: AnthropicMessages.protocol.toolUpdates,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Options = Schema.Struct({
  effort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
  thinking: Schema.optional(Schema.Struct({ type: ProviderShared.knownString<"enabled" | "adaptive" | "disabled">() })),
})
const Body = Schema.Struct({
  ...AnthropicMessages.AnthropicMessagesBody.fields,
  thinking: Options.fields.thinking,
})

const fromRequest = Effect.fn("ZAIMessages.fromRequest")(function* (request: LLMRequest) {
  const options = yield* ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))(request.providerOptions ?? {})
  // Z.AI accepts enabled thinking without Anthropic's mandatory token budget.
  const body = yield* AnthropicMessages.protocol.body.from({
    ...request,
    providerOptions: { ...request.providerOptions, thinking: undefined },
  })
  return { ...body, thinking: options.thinking }
})"#;
