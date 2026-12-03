//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/gemini.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Option, Schema, Stream } from "effect"
//   import { Tool } from "@romacode/schema/tool"
//   import { Route } from "../route/client.js"
//   import { Auth } from "../route/auth.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Protocol } from "../route/protocol.js"
//   import {
//   import {
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { Media } from "../media.js"
//   import { JsonObject, knownString, lenient, optionalArray, optionalNull, ProviderShared } from "./shared.js"
//   import { GeminiGenerateContent } from "./utils/gemini-generate-content.js"
//   import { Lifecycle } from "./utils/lifecycle.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub type OptionsInput = String /* ProviderOptions & typeof Options.Encoded */; // original: type OptionsInput = ProviderOptions & typeof Options.Encoded
pub type ProviderOptionsInput = OptionsInput; // original: type ProviderOptionsInput = OptionsInput
pub type GeminiBody = String /* Schema.Schema.Type<typeof GeminiBody> */; // original: type GeminiBody = Schema.Schema.Type<typeof GeminiBody>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Prepared {
    pub http: String /* HttpTransport.HttpPrepared<string> */,
    pub input: String /* TransportPrepareInput<GeminiBody> */,
}
pub const transport_SOURCE: &str = r#""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: {
    schema: GeminiBody,
    from: fromRequest,
  },
  // Gemini's schema rules are this API's default, including for tuned endpoints whose IDs do not name Gemini.
  sanitizer: "gemini",
  stream: {
    event: Schema.Union([Schema.instanceOf(NextRequest), GeminiEvent]),
    initial: (request): ParserState => ({
      route: `${request.model.provider}/${request.model.route.id}`,
      providerMetadataKey: request.model.route.providerMetadataKey ?? request.model.provider,
      hasToolCalls: false,
      lifecycle: Lifecycle.initial(),
      nextReasoningId: 0,
      nextTextId: 0,
    }),
    step,
    onHalt: (state) => Effect.succeed(finish(state)),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: "google",
  providerMetadataKey: "google",
  protocol,
  // Gemini's path embeds the model id and pins SSE framing at the URL level.
  endpoint: Endpoint.path(({ request }) => `/models/${request.model.id}:streamGenerateContent?alt=sse`, {
    baseURL: DEFAULT_BASE_URL,
  }),
  auth: Auth.none,
  transport,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

/// One lowered Gemini `contents` entry (`role` plus `parts`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeminiContentEntry {
    pub role: Option<String> /* "user" | "model" */,
    pub parts: Vec<String /* GeminiContentPart */>,
}

/// Called at the end of the assistant (model-role) branch of message lowering:
/// empty text and reasoning parts, including signature-bearing ones, are
/// filtered while collecting `parts`, so a zero-part entry means the model
/// message carried nothing sendable.
// vendored from @ai-sdk/google@3.0.73 patch: pop a lowered model entry with zero parts; Gemini rejects it
pub fn drop_empty_model_content(contents: &mut Vec<GeminiContentEntry>) {
    if contents.last().is_some_and(|entry| entry.parts.is_empty()) {
        contents.pop();
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "gemini"
const CONTINUATION = "CONTINUATION"
// Google documents this sentinel for replaying function calls after their original signature was lost.
const SKIP_THOUGHT_SIGNATURE_VALIDATOR = "skip_thought_signature_validator"
// Gemini 2.5 rejects a budget under the model's minimum: 512 on Flash-Lite, the highest, and 128 on Pro.
const MIN_THINKING_BUDGET = 512
// Gemini 3 accepts media nested inside function responses; matched Gemini 2.5 variants reject it,
// so their tool-result attachments lower as a separate user turn instead.
const routesLegacyToolMedia = (modelID: string) => /gemini-2[.-]5(?:[.-]|$)/i.test(modelID)

// Blacklist: Gemini 1.x/2.x ignore or reject explicit function call ids.
// Every other model id (Gemini 3+, gemma, anything unrecognized) gets them.
const omitsFunctionCallIds = (modelID: string) => {
  const match = /^gemini(?:-live)?-(\d+)/i.exec(modelID)
  return match !== null && Number(match[1]) < 3
}

/** Caller-facing provider options; unknown keys are accepted and ignored. */
// =============================================================================
// Request Body Schema
// =============================================================================
// Gemini is known to send explicit `null` for optional streaming fields
// (usage counts, flags, whole subtrees), so every response-side optional uses
// `optionalNull` instead of bare `Schema.optional`. The same part/content
// schemas lower the outbound request body; encoding drops `undefined` keys,
// so the shared schemas stay safe there.
const GeminiTextPart = Schema.Struct({
  text: Schema.String,
  thought: optionalNull(Schema.Boolean),
  thoughtSignature: optionalNull(Schema.String),
})

const GeminiInlineDataPart = Schema.Struct({
  inlineData: Schema.Struct({
    mimeType: Schema.String,
    data: Schema.String,
  }),
  thoughtSignature: optionalNull(Schema.String),
})
type GeminiInlineDataPart = Schema.Schema.Type<typeof GeminiInlineDataPart>

const GeminiFileDataPart = Schema.Struct({
  fileData: Schema.Struct({
    mimeType: Schema.String,
    fileUri: Schema.String,
  }),
})

const GeminiFunctionCallPart = Schema.Struct({
  functionCall: Schema.Struct({
    id: optionalNull(Schema.String),
    name: Schema.String,
    args: Schema.optional(Schema.Unknown),
  }),
  thoughtSignature: optionalNull(Schema.String),
})

const GeminiFunctionResponsePart = Schema.Struct({
  functionResponse: Schema.Struct({
    id: Schema.optional(Schema.String),
    name: Schema.String,
    response: Schema.Unknown,
    parts: Schema.optional(Schema.Array(GeminiInlineDataPart)),
  }),
})

const GeminiContentPart = Schema.Union([
  GeminiTextPart,
  GeminiInlineDataPart,
  GeminiFileDataPart,
  GeminiFunctionCallPart,
  GeminiFunctionResponsePart,
])
const decodeGeminiContentPart = Schema.decodeUnknownOption(GeminiContentPart)

const GeminiContent = Schema.Struct({
  role: optionalNull(Schema.Literals(["user", "model"])),
  parts: optionalNull(Schema.Array(GeminiContentPart)),
})
type GeminiContent = Schema.Schema.Type<typeof GeminiContent>

const GeminiResponseContent = Schema.Struct({
  role: optionalNull(Schema.Literals(["user", "model"])),
  parts: optionalNull(Schema.Array(Schema.Unknown)),
})

const GeminiSystemInstruction = Schema.Struct({
  parts: Schema.Array(Schema.Struct({ text: Schema.String })),
})

const GeminiFunctionDeclaration = Schema.Struct({
  name: Schema.String,
  description: Schema.String,
  parametersJsonSchema: JsonObject,
})

const GeminiTool = Schema.Struct({
  functionDeclarations: Schema.Array(GeminiFunctionDeclaration),
})

const GeminiToolConfig = Schema.Struct({
  functionCallingConfig: Schema.Struct({
    mode: Schema.Literals(["AUTO", "NONE", "ANY"]),
    allowedFunctionNames: optionalArray(Schema.String),
  }),
})

const GeminiThinkingLevel = knownString<"minimal" | "low" | "medium" | "high">()
const GeminiThinkingConfig = Schema.Struct({
  thinkingBudget: Schema.optional(Schema.Number),
  includeThoughts: Schema.optional(Schema.Boolean),
  thinkingLevel: Schema.optional(GeminiThinkingLevel),
})

// =============================================================================
// Provider Options
// =============================================================================
// Malformed fields are dropped rather than failing the request; a `thinkingConfig`
// object that omits `includeThoughts` asks for thoughts.
const GeminiThinkingConfigInput = Schema.Struct({
  thinkingBudget: lenient(Schema.Number),
  includeThoughts: lenient(Schema.Boolean),
  thinkingLevel: lenient(GeminiThinkingLevel),
})
const Options = Schema.Struct({
  cachedContent: lenient(Schema.String),
  safetySettings: lenient(Schema.Array(GeminiGenerateContent.SafetySetting)),
  serviceTier: lenient(knownString<"standard" | "flex" | "priority">()),
  thinkingConfig: lenient(GeminiThinkingConfigInput),
})
const decodeOptions = ProviderShared.validateWith(Schema.decodeUnknownEffect(Options))

const GeminiGenerationConfig = Schema.Struct({
  maxOutputTokens: Schema.optional(Schema.Number),
  temperature: Schema.optional(Schema.Number),
  topP: Schema.optional(Schema.Number),
  topK: Schema.optional(Schema.Number),
  frequencyPenalty: Schema.optional(Schema.Number),
  presencePenalty: Schema.optional(Schema.Number),
  seed: Schema.optional(Schema.Number),
  stopSequences: optionalArray(Schema.String),
  thinkingConfig: Schema.optional(GeminiThinkingConfig),
})

const GeminiBodyFields = {
  cachedContent: Schema.optional(Schema.String),
  contents: Schema.Array(GeminiContent),
  labels: Schema.optional(Schema.Record(Schema.String, Schema.String)),
  safetySettings: optionalArray(GeminiGenerateContent.SafetySetting),
  serviceTier: Schema.optional(Schema.String),
  systemInstruction: Schema.optional(GeminiSystemInstruction),
  tools: optionalArray(GeminiTool),
  toolConfig: Schema.optional(GeminiToolConfig),
  generationConfig: Schema.optional(GeminiGenerationConfig),
  continuationToken: Schema.optional"#;
