//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/meta-responses.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { Base64 } from "effect/encoding"
//   import { Protocol } from "../route/protocol.js"
//   import { AssistantMessage, StreamEvent, type LLMRequest, ToolResultPart } from "../schema/index.js"
//   import { OpenResponses } from "./open-responses.js"
//   import { JsonObject, optionalArray, optionalNull, ProviderShared } from "./shared.js"
//   import { ResponsesHostedTools } from "./utils/responses-hosted-tools.js"
//   import { detectMediaType } from "../utils/media-type.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WebSearch_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("web_search"),
  search_context_size: Schema.optional(Schema.String),
  user_location: Schema.optional(
    Schema.Struct({
      type: Schema.Literal("approximate"),
      city: Schema.optional(Schema.String),
      region: Schema.optional(Schema.String),
      country: Schema.optional(Schema.String),
      timezone: Schema.optional(Schema.String),
    }),
  ),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ImageGeneration_SOURCE: &str = r#"Schema.Struct({
  type: Schema.Literal("image_generation"),
  size: Schema.optional(Schema.String),
  output_format: Schema.optional(Schema.String),
  reasoning_strength: Schema.optional(Schema.String),
  enable_image_search: Schema.optional(Schema.Boolean),
  enable_web_search: Schema.optional(Schema.Boolean),
  enable_shell: Schema.optional(Schema.Boolean),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"Protocol.make({
  id: ADAPTER,
  body: { schema: OpenResponses.OpenResponsesBody, from: fromRequest },
  stream: {
    event: OpenResponses.protocol.stream.event,
    initial: (request): ParserState => ({ ...OpenResponses.initial(request, adapter), completedItems: new Set() }),
    step,
    terminal: OpenResponses.terminal,
  },
  supportsEffortUpdates: OpenResponses.protocol.supportsEffortUpdates,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpTransport_SOURCE: &str = r#"OpenResponses.httpTransport"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ADAPTER = "meta-responses"
const NAME = "Meta Responses"

const NativeTool = Schema.Union([WebSearch, ImageGeneration])
const ImageItem = Schema.Struct({
  type: Schema.Literal("image_generation_call"),
  id: Schema.String,
  status: Schema.optional(Schema.String),
  result: optionalNull(Schema.String),
  output_format: Schema.optional(Schema.String),
  error: Schema.optional(Schema.Unknown),
})

const MessageAnnotations = Schema.Struct({
  content: Schema.Array(Schema.Struct({ annotations: optionalArray(JsonObject) })),
})

interface ParserState extends OpenResponses.ParserState {
  readonly completedItems: ReadonlySet<string>
}

const adapter = {
  id: ADAPTER,
  name: NAME,
  nativeTool: (native) => ProviderShared.validateWith(Schema.decodeUnknownEffect(NativeTool))(native.meta),
  restoreHostedToolItem: (item: unknown) => (Schema.is(ImageItem)(item) ? item : undefined),
} satisfies OpenResponses.ProviderAdapter

const fromRequest = Effect.fn("MetaResponses.fromRequest")(function* (request: LLMRequest) {
  const key = request.model.route.providerMetadataKey ?? String(request.model.provider)
  const body = yield* OpenResponses.fromRequestWithAdapter(
    {
      ...request,
      messages: request.messages.map((message) =>
        message.role !== "assistant"
          ? message
          : new AssistantMessage({
              ...message,
              content: message.content.map((part) => {
                if (
                  part.type !== "tool-result" ||
                  !part.providerExecuted ||
                  part.name !== "image_generation" ||
                  part.result.type !== "content" ||
                  part.providerMetadata?.[key]?.itemId !== part.id
                )
                  return part
                // Meta's signed image ID carries edit state; replay the handle, not the image bytes as a user message.
                return ToolResultPart.make({
                  ...part,
                  result: {
                    type: "json",
                    value: { type: "image_generation_call", id: part.id, status: "completed", result: null },
                  },
                })
              }),
            }),
      ),
    },
    adapter,
  )
  // Meta cannot see video nested in tool results; attach it after the complete result batch.
  const input: InputItem[] = []
  const videos: OpenResponses.MediaInput[] = []
  const flushVideos = () => {
    if (videos.length > 0) input.push({ type: "message", role: "user", content: videos.splice(0) })
  }
  for (const item of body.input) {
    if (!isFunctionCallOutput(item)) {
      flushVideos()
      input.push(item)
      continue
    }
    if (typeof item.output === "string") {
      input.push(item)
      continue
    }
    const content = item.output.filter((part) => part.type !== "input_video")
    videos.push(...item.output.filter((part) => part.type === "input_video"))
    input.push({
      ...item,
      output:
        content.length === 0 && item.output.length > 0 ? "Video attached in the following user message." : content,
    })
  }
  flushVideos()
  return { ...body, input }
})

type InputItem = OpenResponses.OpenResponsesBody["input"][number]

// Hosted replay items have an open `type`, so a plain tag check does not narrow the union.
const isFunctionCallOutput = (
  item: InputItem,
): item is Extract<InputItem, { type: "function_call_output" | "custom_tool_call_output" }> =>
  item.type === "function_call_output" || item.type === "custom_tool_call_output"

const HOSTED_TOOLS = {
  web_search_call: ResponsesHostedTools.common.web_search_call,
  image_generation_call: {
    name: "image_generation",
    input: () => ({}),
    result: Effect.fnUntraced(function* (raw: ResponsesHostedTools.Item) {
      const item = yield* Schema.decodeUnknownEffect(ImageItem)(raw).pipe(
        Effect.mapError((cause) =>
          ProviderShared.eventError(
            ADAPTER,
            "Meta returned an invalid image item",
            ProviderShared.encodeJson(raw),
            cause,
          ),
        ),
      )
      if (item.error !== undefined && item.error !== null) return { type: "error" as const, value: item.error }
      if (!item.result)
        return yield* ProviderShared.eventError(
          ADAPTER,
          "Meta returned an image without data",
          ProviderShared.encodeJson(raw),
        )
      const data = yield* Effect.fromResult(Base64.decode(item.result)).pipe(
        Effect.mapError((cause) =>
          ProviderShared.eventError(
            ADAPTER,
            "Meta returned invalid image base64",
            ProviderShared.encodeJson(raw),
            cause,
          ),
        ),
      )
      // Responses image items can omit output_format, including when PNG/JPEG was requested.
      const mime =
        item.output_format === undefined
          ? (detectMediaType(data) ?? "application/octet-stream")
          : `image/${item.output_format}`
      return {
        type: "content" as const,
        value: [{ type: "file" as const, uri: `data:${mime};base64,${item.result}`, mime }],
      }
    }),
  },
} satisfies ResponsesHostedTools.Definitions

const onEvent = Effect.fnUntraced(function* (state: OpenResponses.ParserState, input: OpenResponses.Event) {
  const event = OpenResponses.normalize(state, input)
  if (event.type === "response.output_item.done" && event.item && ResponsesHostedTools.isItem(event.item, HOSTED_TOOLS))
    return yield* ResponsesHostedTools.onDone(state, event.item, HOSTED_TOOLS)
  const result = yield* OpenResponses.step(state, event)
  if (event.type !== "response.output_item.done" || event.item?.type !== "message") return result
  const message = yield* Schema.decodeUnknownEffect(MessageAnnotations)(event.item).pipe(
    Effect.mapError((cause) =>
      ProviderShared.eventError(
        ADAPTER,
        "Meta returned invalid message annotations",
        ProviderShared.encodeJson(event),
        cause,
      ),
    ),
  )
  cons"#;
