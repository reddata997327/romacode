//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/anthropic-messages.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Buffer } from "node:buffer"
//   import { Effect, Option, Schema, SchemaGetter } from "effect"
//   import { Tool } from "@romacode/schema/tool"
//   import { Route } from "../route/client.js"
//   import { Auth } from "../route/auth.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Framing } from "../route/framing.js"
//   import { Protocol } from "../route/protocol.js"
//   import { Headers } from "effect/http"
//   import { HttpTransport } from "../route/transport/index.js"
//   import {
//   import { JsonObject, knownString, optionalArray, optionalNull, ProviderShared, withUntypedFrames } from "./shared.js"
//   import { classifyProviderFailure } from "../provider-error.js"
//   import { effortUpdate, resolveEffortUpdates } from "../effort-updates.js"
//   import { addsTools, toolsUpdate, type ToolUpdateEncoding } from "../tool-updates.js"
//   import * as Cache from "./utils/cache.js"
//   import { claudeVersion, supportsThinkingBlockBinding, THINKING_BINDING_BETA } from "./utils/claude-model.js"
//   import { Lifecycle } from "./utils/lifecycle.js"
//   import { ToolStream } from "./utils/tool-stream.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.anthropic.com/v1";
pub const PATH: &str = "/messages";
pub const DEFAULT_MAX_TOKENS_SOURCE: &str = r#"32_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const framing_SOURCE: &str = r#"Framing.sseEvents(SSE_EVENTS)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ThinkingInput = String /* typeof Thinking.Encoded */; // original: type ThinkingInput = typeof Thinking.Encoded
pub type OptionsInput = String /* ProviderOptions & typeof Options.Encoded */; // original: type OptionsInput = ProviderOptions & typeof Options.Encoded
pub type ProviderOptionsInput = OptionsInput; // original: type ProviderOptionsInput = OptionsInput
pub const ContextManagement_SOURCE: &str = r#"Schema.Struct({
  edits: Schema.Array(
    Schema.Struct({
      type: Schema.Literal("compact_20260112"),
      trigger: Schema.optional(
        Schema.Struct({
          type: Schema.Literal("input_tokens"),
          value: Schema.Int.check(Schema.isGreaterThanOrEqualTo(50000)),
        }),
      ),
      pauseAfterCompaction: Schema.optional(Schema.Boolean),
      instructions: Schema.optional(Schema.String),
    }),
  ),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ContextManagement = String /* typeof ContextManagement.Type */; // original: type ContextManagement = typeof ContextManagement.Type
pub const AnthropicMessagesBody_SOURCE: &str = r#"Schema.Struct(AnthropicBodyFields)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type AnthropicMessagesBody = String /* Schema.Schema.Type<typeof AnthropicMessagesBody> */; // original: type AnthropicMessagesBody = Schema.Schema.Type<typeof AnthropicMessagesBody>
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: {
    schema: AnthropicMessagesBody,
    from: fromRequest,
  },
  stream: {
    event: Protocol.jsonEvent(AnthropicEvent),
    initial: (request) => ({
      provider: request.model.provider,
      compactions: {},
      providerMetadataKey: request.model.route.providerMetadataKey ?? request.model.provider,
      tools: ToolStream.empty<number>(),
      reasoningSignatures: {},
      lifecycle: Lifecycle.initial(),
    }),
    step,
  },
  supportsEffortUpdates,
  toolUpdates,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const transport_SOURCE: &str = r#"<
  Body extends Pick<AnthropicMessagesBody, "messages" | "context_management" | "thinking" | "speed">,
>() => {
  const http = HttpTransport.httpJson<Body, string>({ framing })
  return {
    ...http,
    prepare: (input: Parameters<typeof http.prepare>[0]) => {
      const requiredBetas = requiredBetaHeaders(input.body)
      if (requiredBetas.length === 0) return http.prepare(input)
      const headers = Headers.fromInput(input.request.http?.headers)
      const existingBetas = (headers["anthropic-beta"] ?? "")
        .split(",")
        .map((item) => item.trim())
        .filter(Boolean)
      const betas = new Set([...existingBetas, ...requiredBetas])
      return http.prepare({
        ...input,
        request: {
          ...input.request,
          http: { ...input.request.http, headers: { ...headers, "anthropic-beta": [...betas].join(",") } },
        },
      })
    },
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  id: ADAPTER,
  provider: "anthropic",
  providerMetadataKey: "anthropic",
  protocol,
  endpoint: Endpoint.path((input) => (input.request.model.provider === "anthropic" ? `${PATH}?beta=true` : PATH), {
    baseURL: DEFAULT_BASE_URL,
  }),
  auth: Auth.none,
  transport: transport<AnthropicMessagesBody>(),
  headers: () => ({ "anthropic-version": "2023-06-01" }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "anthropic-messages"
const MIN_THINKING_BUDGET = 1_024
const DEFAULT_EFFORT = "high"

const SSE_EVENTS = new Set([
  "message",
  "message_start",
  "message_delta",
  "message_stop",
  "content_block_start",
  "content_block_delta",
  "content_block_stop",
  "ping",
  "error",
])
/** Caller-facing provider options; unknown keys are accepted and ignored. `Options.Type` is the wire-ready form. */
// =============================================================================
// Request Body Schema
// =============================================================================
const AnthropicCacheControl = Schema.Struct({
  type: Schema.tag("ephemeral"),
  ttl: Schema.optional(CacheTTL),
})
const AnthropicServiceTier = knownString<"auto" | "standard_only">()
const AnthropicSpeed = knownString<"fast" | "standard">()

const AnthropicTextBlock = Schema.Struct({
  type: Schema.tag("text"),
  text: Schema.String,
  cache_control: Schema.optional(AnthropicCacheControl),
})
type AnthropicTextBlock = Schema.Schema.Type<typeof AnthropicTextBlock>

// SDK: Base64ImageSource:201 {type:"base64", media_type:"image/jpeg"|... , data}, URLImageSource:3817 {type:"url", url}, FileImageSource:2350 {type:"file", file_id}
// SDK: ImageBlockParam:2356 {source: Base64|URL|File, cache_control, transformations:2381 {oversized_image?}}
const AnthropicBase64ImageSource = Schema.Struct({
  type: Schema.tag("base64"),
  media_type: Schema.String,
  data: Schema.String,
})
const AnthropicURLImageSource = Schema.Struct({ type: Schema.tag("url"), url: Schema.String })
const AnthropicFileImageSource = Schema.Struct({ type: Schema.tag("file"), file_id: Schema.String })
const AnthropicImageSource = Schema.Union([
  AnthropicBase64ImageSource,
  AnthropicURLImageSource,
  AnthropicFileImageSource,
])
const AnthropicImageTransformations = Schema.Struct({
  oversized_image: Schema.optional(Schema.Literals(["downsize", "error"])),
})

const AnthropicImageBlock = Schema.Struct({
  type: Schema.tag("image"),
  source: AnthropicImageSource,
  cache_control: Schema.optional(AnthropicCacheControl),
  transformations: Schema.optional(AnthropicImageTransformations),
})
type AnthropicImageBlock = Schema.Schema.Type<typeof AnthropicImageBlock>

const AnthropicVideoBlock = Schema.Struct({
  type: Schema.tag("video"),
  source: AnthropicImageSource,
  cache_control: Schema.optional(AnthropicCacheControl),
})
type AnthropicVideoBlock = Schema.Schema.Type<typeof AnthropicVideoBlock>

// SDK: Base64PDFSource:209 {type:"base64", media_type:"application/pdf", data}, PlainTextSource:2716 {type:"text", media_type:"text/plain", data},
// SDK: URLPDFSource:3823 {type:"url", url}, FileDocumentSource:2344 {type:"file", file_id}, ContentBlockSource:2266 {type:"content", content}
// SDK: DocumentBlockParam:2297 {source: 5-way union, cache_control, citations, context, title}
const AnthropicBase64PDFSource = Schema.Struct({
  type: Schema.tag("base64"),
  media_type: Schema.Literal("application/pdf"),
  data: Schema.String,
})
const AnthropicPlainTextSource = Schema.Struct({
  type: Schema.tag("text"),
  media_type: Schema.Literal("text/plain"),
  data: Schema.String,
})
const AnthropicURLPDFSource = Schema.Struct({ type: Schema.tag("url"), url: Schema.String })
const AnthropicFileDocumentSource = Schema.Struct({ type: Schema.tag("file"), file_id: Schema.String })
const AnthropicDocumentSource = Schema.Union([
  AnthropicBase64PDFSource,
  AnthropicPlainTextSource,
  AnthropicURLPDFSource,
  AnthropicFileDocumentSource,
])

const AnthropicDocumentBlock = Schema.Struct({
  type: Schema.tag("document"),
  source: AnthropicDocumentSource,
  cache_control: Schema.optional(AnthropicCacheControl),
  title: Schema.optional(Schema.String),
  context: Schema.optional(Schema.String),
  citations: Schema.optional(Schema.Struct({ enabled: Schema.Boolean })),
})
type AnthropicDocumentBlock = Schema.Schema.Type<typeof AnthropicDocumentBlock>

const AnthropicThinkingBlock = Schema.Struct({
  type: Schema.tag("thinking"),
  thinking: Schema.String,
  signature: Schema.String,
  cache_control: Schema.optional(AnthropicCacheControl),
})

// Safety-filtered thinking arrives as an opaque encrypted `data` payload with
// no visible text. It must round-trip verbatim so multi-turn thinking + tool
// use conversations keep their reasoning continuity.
const AnthropicRedactedThinkingBlock = Schema.Struct({
  type: Schema.tag("redacted_thinking"),
  data: Schema.String,
  cache_control: Schema.optional(AnthropicCacheControl),
})

const AnthropicToolUseBlock = Schema.Struct({
  type: Schema.tag("tool_use"),
  id: Schema.String,
  name: Schema.String,
  input: Schema.Unknown,
  cache_control: Schema.optional(AnthropicCacheControl),
})
type AnthropicToolUseBlock = Schema.Schema.Type<typeof AnthropicToolUseBlock>

const AnthropicServerToolUseBlock = Schema.Struct({
  type: Schema.tag("server_tool_use"),
  id: Schema.String,
  name: Schema.String,
  input: Schema.Unknown,
  cache_control: Schema.optional(AnthropicCacheControl),
})
type AnthropicServerToolUseBlock = Schema.Schema.Type<typeof AnthropicServerToolUseBlock>

// Server tool result blocks: web_search_tool_result, code_execution_tool_result,
// and web_fetch_tool_result. The provider executes the tool and inlines the
// structured result into the assistant turn — there is no client tool_result
// round-trip. We round-trip the structured `content` payload as opaque JSON so
// the next request can echo it back when continuing the conversation.
const AnthropicServerToolResultType = Schema.Literals([
  "web_search_tool_result",
  "code_execution_tool_result",
  "web_fetch_tool_result",
])
type AnthropicServerToolResultType = Schema.Schema.Type<typeof AnthropicServerToolResultType>

const AnthropicServerToolResultBlock = Schema.Struct({
  type: AnthropicServerToolResultType,
  tool_use_id: Schema.String,
  content: Schema.Unknown,
  cache_control: Schema.optional(AnthropicCacheControl),
})
type AnthropicServerToo"#;
