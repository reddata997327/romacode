//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/openai-responses.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Base64 } from "effect/encoding"
//   import { Headers } from "effect/http"
//   import { Route } from "../route/client.js"
//   import { Auth } from "../route/auth.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { Protocol } from "../route/protocol.js"
//   import { HttpTransport } from "../route/transport/index.js"
//   import type { LLMRequest, ToolChanges, ToolDefinition, ToolEntry } from "../schema/index.js"
//   import { requestTTL } from "../cache-policy.js"
//   import { resolveEffortUpdates } from "../effort-updates.js"
//   import { addsTools, toolUpdateKinds, type ToolUpdateEncoding } from "../tool-updates.js"
//   import { OpenResponses } from "./open-responses.js"
//   import { OpenResponsesOptions } from "./utils/open-responses-options.js"
//   import { JsonObject, lenient, optionalArray, optionalNull, ProviderShared } from "./shared.js"
//   import { ResponsesHostedTools } from "./utils/responses-hosted-tools.js"
//   import { OpenResponsesChannel } from "./open-responses-channel.js"
//   import { ResponsesCompaction } from "./utils/responses-compaction.js"
//   import { ResponsesCheckpoint } from "./utils/responses-checkpoint.js"
//   import * as Cache from "./utils/cache.js"
//   import { OpenAIFreeform } from "./openai-freeform.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://api.openai.com/v1";
pub const PATH_SOURCE: &str = r#"OpenResponses.PATH"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ContextManagement_SOURCE: &str = r#"Schema.Array(
  Schema.Struct({
    type: Schema.Literal("compaction"),
    compactThreshold: Schema.optional(Schema.Int.check(Schema.isGreaterThan(0))),
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ContextManagement = String /* typeof ContextManagement.Type */; // original: type ContextManagement = typeof ContextManagement.Type
pub const ReasoningMode_SOURCE: &str = r#"ProviderShared.knownString<"standard" | "pro">()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningMode = String /* typeof ReasoningMode.Type */; // original: type ReasoningMode = typeof ReasoningMode.Type
pub const ReasoningContext_SOURCE: &str = r#"ProviderShared.knownString<"auto" | "current_turn" | "all_turns">()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ReasoningContext = String /* typeof ReasoningContext.Type */; // original: type ReasoningContext = typeof ReasoningContext.Type
pub type OpenAIResponsesBody = String /* Schema.Schema.Type<typeof OpenAIResponsesBody> */; // original: type OpenAIResponsesBody = Schema.Schema.Type<typeof OpenAIResponsesBody>
pub const CompactionTrigger_SOURCE: &str = r#"Schema.Struct({ type: Schema.Literal("compaction_trigger") })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: {
    schema: OpenAIResponsesBody,
    from: fromRequest,
  },
  stream: ResponsesHostedTools.stream(adapter, HOSTED_TOOLS, (state, event) => {
    if (event.type !== "response.reasoning_text.delta") return undefined
    return event.item_id !== undefined
      ? Effect.succeed(OpenResponses.onReasoningDelta(state, event, event.item_id))
      : ProviderShared.eventError(ADAPTER, `${event.type} is missing item_id`)
  }),
  supportsEffortUpdates,
  toolUpdates,
  namespaces: true,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpTransport_SOURCE: &str = r#"HttpTransport.sseJson.with<OpenAIResponsesBody>()"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const channelTransport_SOURCE: &str = r#"OpenResponsesChannel.transport<OpenAIResponsesBody>"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const transport_SOURCE: &str = r#"channelTransport({
  id: ADAPTER,
  name: NAME,
  rotateAfterMs: WEBSOCKET_ROTATE_AFTER_MS,
  headers: (headers) => Headers.set(headers, "openai-beta", headers["openai-beta"] ?? WEBSOCKET_PROTOCOL_HEADER),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"Route.make({
  compact: {
    endpoint: ResponsesCompaction.make(adapter, (request) => {
      const custom = OpenAIFreeform.tools(request)
      return Effect.forEach(request.tools, (tool) => lowerToolEntry(tool, custom))
    }),
    trigger: ResponsesCheckpoint.make(checkpointBody),
  },
  id: ADAPTER,
  provider: "openai",
  providerMetadataKey: "openai",
  protocol,
  endpoint,
  auth,
  transport,
  options: { providerOptions: { store: false, include: ["reasoning.encrypted_content"] } },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "openai-responses"
const NAME = "OpenAI Responses"
const WEBSOCKET_PROTOCOL_HEADER = "responses_websockets=2026-02-06"
const WEBSOCKET_ROTATE_AFTER_MS = 55 * 60 * 1000
const ReasoningOptions = Schema.Struct({
  reasoningMode: lenient(ReasoningMode),
  reasoningContext: lenient(ReasoningContext),
})

const OpenAIResponsesImageGenerationTool = Schema.Struct({
  type: Schema.tag("image_generation"),
  action: Schema.optional(Schema.Literals(["auto", "generate", "edit"])),
  background: Schema.optional(Schema.Literals(["auto", "opaque", "transparent"])),
  input_fidelity: Schema.optional(Schema.Literals(["low", "high"])),
  output_compression: Schema.optional(Schema.Int.check(Schema.isBetween({ minimum: 0, maximum: 100 }))),
  output_format: Schema.optional(Schema.Literals(["png", "jpeg", "webp"])),
  partial_images: Schema.optional(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))),
  quality: Schema.optional(Schema.Literals(["auto", "low", "medium", "high"])),
  size: Schema.optional(
    Schema.String.check(
      Schema.makeFilter((value) => {
        if (value === "auto") return undefined
        const match = /^(\d+)x(\d+)$/.exec(value)
        if (!match) return "image size must be `auto` or `{width}x{height}`"
        return Number(match[1]) > 0 && Number(match[2]) > 0 ? undefined : "image dimensions must be positive integers"
      }),
    ),
  ),
})

const OpenAIResponsesHostedToolItem = Schema.Union([
  Schema.StructWithRest(
    Schema.Struct({
      type: Schema.tag("computer_call"),
      id: Schema.String,
      status: Schema.optional(Schema.String),
      call_id: Schema.optional(Schema.String),
      action: optionalNull(JsonObject),
      pending_safety_checks: Schema.optional(Schema.Array(JsonObject)),
    }),
    [JsonObject],
  ),
  Schema.StructWithRest(
    Schema.Struct({
      type: Schema.tag("web_search_preview_call"),
      id: Schema.String,
      status: Schema.optional(Schema.String),
      action: optionalNull(JsonObject),
    }),
    [JsonObject],
  ),
  Schema.StructWithRest(
    Schema.Struct({
      type: Schema.tag("image_generation_call"),
      id: Schema.String,
      status: Schema.optional(Schema.String),
      result: optionalNull(Schema.String),
      output_format: Schema.optional(Schema.Literals(["png", "jpeg", "webp"])),
      revised_prompt: optionalNull(Schema.String),
    }),
    [JsonObject],
  ),
])

const OpenAIResponsesNamespace = Schema.Struct({
  type: Schema.tag("namespace"),
  name: Schema.String,
  description: Schema.String,
  tools: Schema.Array(OpenResponses.Tool),
})

const OpenAIResponsesTools = Schema.Union([
  OpenResponses.Tool,
  OpenResponses.CustomTool,
  OpenAIResponsesNamespace,
  OpenAIResponsesImageGenerationTool,
])

const OpenAIResponsesToolChoice = Schema.Union([
  OpenResponses.ToolChoice,
  Schema.Struct({ type: Schema.tag("image_generation") }),
])

const OpenAIResponsesCoreFields = {
  ...OpenResponses.coreFields,
  prompt_cache_retention: Schema.optional(Schema.String),
  prompt_cache_options: Schema.optional(Schema.Struct({ ttl: Schema.optional(Schema.String) })),
  tools: optionalArray(OpenAIResponsesTools),
  tool_choice: Schema.optional(OpenAIResponsesToolChoice),
  reasoning: Schema.optional(
    Schema.Struct({
      effort: Schema.optional(OpenResponsesOptions.ReasoningEffort),
      summary: Schema.optional(Schema.Literals(["auto", "concise", "detailed"])),
      mode: Schema.optional(ReasoningMode),
      context: Schema.optional(ReasoningContext),
    }),
  ),
  context_management: Schema.optional(
    Schema.Array(
      Schema.Struct({
        type: Schema.Literal("compaction"),
        compact_threshold: Schema.optional(Schema.Int.check(Schema.isGreaterThan(0))),
      }),
    ),
  ),
}

const OpenAIResponsesBody = Schema.Struct({
  ...OpenAIResponsesCoreFields,
  stream: Schema.Literal(true),
})
/** Request control, never conversation content. */
const CheckpointBody = Schema.Struct({
  ...OpenAIResponsesBody.fields,
  input: Schema.Array(Schema.Union([OpenResponses.InputItem, CompactionTrigger])),
})

const adapter = {
  id: ADAPTER,
  name: NAME,
  restoreHostedToolItem: (item: unknown) => (Schema.is(OpenAIResponsesHostedToolItem)(item) ? item : undefined),
} satisfies OpenResponses.ProviderAdapter

// GPT-6 and later default to `configuration_update` support, except in `reasoning.mode: "pro"`
// or alongside automatic `context_management` compaction.
const supportsEffortUpdates = (request: LLMRequest) => {
  if (request.providerOptions?.contextManagement !== undefined) return false
  if (request.providerOptions?.reasoningMode === "pro") return false
  if (Schema.is(Schema.Struct({ mode: Schema.Literal("pro") }))(request.http?.body?.reasoning)) return false
  const override = request.model.capabilities?.reasoning?.updates
  if (override !== undefined) return override
  const match = /(?:^|\/)gpt-(\d+)(?:\.\d+)?(?:-|$)/i.exec(request.model.id)
  return match !== null && Number(match[1]) >= 6
}

// `additional_tools` adds tools, and redefines one by name only when that one was declared through `additional_tools`
// too. So a model whose `tools.updates` includes "add" gets every tool the request declares in a leading
// `additional_tools` item instead of top-level `tools`; without "add" nothing goes in place. Later additions and
// redefinitions ("replace") are later items. The API can't withdraw a tool, so a removal ("remove") is announced in
// a developer message and the tool stays declared. Hosted tools stay in `tools`, since the model doesn't use one
// declared in `additional_tools`, and changing one folds.
const toolUpdates = {
  kinds: ["add", "remove", "replace"],
  placeable: (request) => declaresInPlace(request),
  declarable: (tool) => !isHostedTool(tool),
} satisfies ToolUpdateEncoding

const isHostedTool = (tool: ToolEntry) => tool.type === "tool" && tool.native !== undefined

// Automatic `context_management` compaction drops developer messages, removal notices incl"#;
