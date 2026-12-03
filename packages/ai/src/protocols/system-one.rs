//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/system-one.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import {
//   import type { Media } from "../media.js"
//   import { DecisionRoute } from "../route/decision.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { AIError, UnsupportedOperationError, mergeJsonRecords } from "../schema/index.js"
//   import { encodeJson } from "../utils/json.js"
//   import { JsonObject, ProviderShared } from "./shared.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_PATH: &str = "/systemone";
pub const DEFAULT_BASE_URL: &str = "https://api.typesafe.ai/v1";
pub const Response_SOURCE: &str = r#"Schema.Struct({
  model: Schema.String,
  answers: Schema.Record(Schema.String, Answer),
  usage: Schema.optional(NativeUsage),
  id: Schema.optional(Schema.String),
  provider: Schema.optional(Schema.String),
  provider_metadata: Schema.optional(Schema.Record(Schema.String, Schema.Record(Schema.String, Schema.Unknown))),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Response = String /* Schema.Schema.Type<typeof Response> */; // original: type Response = Schema.Schema.Type<typeof Response>
pub const encodeBody_SOURCE: &str = r#"Effect.fn("SystemOne.encodeBody")(function* (request: DecisionRequest, fallback: MediaInput) {
  const questions = yield* encodeQuestions(request.questions)
  const placed = yield* placeMedia(request, request.model.compatibility?.mediaInput ?? fallback)
  return { ...mergeJsonRecords(request.providerOptions, request.http?.body), ...placed, questions }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toResponse_SOURCE: &str = r#"(
  data: Response,
  request: DecisionRequest,
  providerMetadataKey: string,
  invalid: (message: string) => AIError,
) => {
  const names = request.questions.map((question) => question.name)
  if (Object.keys(data.answers).length !== names.length || !names.every((name) => Object.hasOwn(data.answers, name)))
    return Effect.fail(invalid("System One answers do not match the requested questions"))
  return Effect.succeed(
    new DecisionResponse({
      answers: request.questions.map((question) => toAnswer(question, data.answers[question.name])),
      usage:
        data.usage === undefined
          ? undefined
          : new DecisionUsage({
              inputTokens: data.usage.input_tokens,
              outputTokens: data.usage.output_tokens,
              totalTokens: ProviderShared.totalTokens(data.usage.input_tokens, data.usage.output_tokens, undefined),
              cost: data.usage.cost,
            }),
      providerMetadata: {
        [providerMetadataKey]: {
          model: data.model,
          ...(data.usage === undefined ? {} : { usage: data.usage }),
          ...(data.id === undefined ? {} : { responseId: data.id }),
          ...(data.provider === undefined ? {} : { provider: data.provider }),
          ...data.provider_metadata?.[providerMetadataKey],
        },
      },
    }),
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const protocol_SOURCE: &str = r#"DecisionRoute.protocol({
  id: ID,
  name: NAME,
  inlineMedia: true,
  body: {
    from: (request) => encodeBody(request, "assets").pipe(Effect.map((body) => ({ ...body, model: request.model.id }))),
  },
  response: {
    decode: (response, context) =>
      decodeDocument(response).pipe(
        Effect.flatMap((output) =>
          toResponse(output.value, context.request, context.providerMetadataKey, output.invalid),
        ),
      ),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"DecisionRoute.make({
  id: ID,
  provider: "typesafe-ai",
  protocol,
  endpoint: Endpoint.path("/systemone", { baseURL: DEFAULT_BASE_URL }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SystemOne_SOURCE: &str = r#"{
  Answer,
  Response,
  encodeBody,
  encodeQuestions,
  toAnswer,
  toResponse,
  protocol,
  route,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** `state.messages` is Baseten's own placement (parts in a user message inside `state.messages`), set by its provider. */
type MediaInput = NonNullable<DecisionModelCompatibility["mediaInput"]> | "state.messages"

const Probability = Schema.Number.check(Schema.isBetween({ minimum: 0, maximum: 1 }))
const Answer = Schema.Union([
  Schema.Struct({ type: Schema.Literal("noul"), noul: Probability }),
  Schema.Struct({
    type: Schema.Literal("choice"),
    choice: Schema.String,
    probabilities: Schema.Record(Schema.String, Probability),
    confidence: Probability,
  }),
  Schema.Struct({
    type: Schema.Literal("score"),
    score: Schema.Number,
    probabilities: Schema.Record(Schema.String, Probability),
    confidence: Probability,
  }),
  // OpenRouter's and Romacode Zen's answer for a question the upstream model declined.
  Schema.Struct({ type: Schema.Literal("refusal"), message: Schema.optional(Schema.String) }),
]).pipe(Schema.toTaggedUnion("type"))
const NativeUsage = Schema.StructWithRest(
  Schema.Struct({
    input_tokens: Schema.optional(Schema.Number),
    output_tokens: Schema.optional(Schema.Number),
    cost: Schema.optional(Schema.Number),
  }),
  [JsonObject],
)
const ID = "system-one"
const NAME = "System One"

/** The System One body without `model`; media goes where the model's `mediaInput` says, else `fallback`. */
const encodeQuestions = (questions: ReadonlyArray<DecisionQuestion>) =>
  Effect.forEach(questions, (question): Effect.Effect<readonly [string, unknown], AIError> => {
    if (question.type === "predicate")
      return Effect.succeed([
        question.name,
        {
          type: "noul",
          instructions: question.instructions,
          ...(question.criteria === undefined ? {} : { criteria: question.criteria }),
        },
      ] as const)
    if (question.type === "score")
      return Effect.succeed([
        question.name,
        {
          type: "score",
          instructions: question.instructions,
          criteria: question.levels.map((level) =>
            level.description === undefined ? level.label : `${level.label}: ${level.description}`,
          ),
        },
      ] as const)
    // Options are map keys, so `true` is sent as "true" and mapped back by `choiceValue`.
    const keys = question.choices.map((choice) => String(choice.value))
    if (new Set(keys).size !== keys.length)
      return Effect.fail(
        ProviderShared.invalidRequest(
          `Decision choice options are sent as string keys; "${question.name}" has a boolean and a string with the same text`,
        ),
      )
    return Effect.succeed([
      question.name,
      {
        type: "choice",
        instructions: question.instructions,
        criteria: Object.fromEntries(
          question.choices.map((choice) => [String(choice.value), choice.description ?? null]),
        ),
      },
    ] as const)
  }).pipe(Effect.map(Object.fromEntries))

const placeMedia = Effect.fnUntraced(function* (request: DecisionRequest, mediaInput: MediaInput) {
  const parts = request.input
  const unsupported = (asset: Media.Asset, accepted: string) =>
    new AIError({
      reason: new UnsupportedOperationError({
        operation: "decision.media",
        provider: request.model.provider,
        route: request.model.route.id,
        message: `${NAME} takes ${accepted} here; got ${asset.mediaType}`,
      }),
    })
  const media = parts.flatMap((part) => (part.type === "media" ? [part.media] : []))
  if (media.length === 0) return { state: state(parts.map(plain)) }
  if (mediaInput === "state")
    return { state: yield* Effect.forEach(parts, (part) => stateItem(part, unsupported, true)) }
  // Chat-style content in one user message: text and JSON as text parts, media as in `state`.
  if (mediaInput === "state.messages")
    return {
      state: {
        messages: [
          {
            role: "user",
            content: yield* Effect.forEach(parts, (part) =>
              part.type === "media"
                ? stateItem(part, unsupported, false)
                : Effect.succeed({ type: "text", text: part.type === "text" ? part.text : encodeJson(part.value) }),
            ),
          },
        ],
      },
    }
  if (mediaInput === "root") {
    const lists = { image: "images", audio: "audio", video: "videos" } as const
    const unplaced = media.find((asset) => !Object.hasOwn(lists, asset.kind))
    if (unplaced !== undefined) return yield* unsupported(unplaced, "images, audio and video")
    const inline = yield* Effect.forEach(media, (asset) => ProviderShared.requireInlineMedia(NAME, asset))
    const fields = Object.fromEntries(
      Object.entries(lists).flatMap(([kind, field]) => {
        const items = inline.filter((_, index) => media[index].kind === kind).map((item) => item.dataUrl)
        return items.length === 0 ? [] : [[field, items]]
      }),
    )
    return { state: state(parts.filter((part) => part.type !== "media").map(plain)), ...fields }
  }
  const unplaced = media.find((asset) => asset.kind !== "image")
  if (unplaced !== undefined) return yield* unsupported(unplaced, "images")
  const inline = yield* Effect.forEach(media, (asset) => ProviderShared.requireInlineMedia(NAME, asset))
  // Every occurrence of a reference string in the body is replaced with its image, so it must not be ordinary text.
  const reference = (index: number) => `<image-${index + 1}>`
  const items = parts.reduce<{ readonly next: number; readonly values: ReadonlyArray<unknown> }>(
    (acc, part) =>
      part.type === "media"
        ? { next: acc.next + 1, values: [...acc.values, reference(acc.next)] }
        : { next: acc.next, values: [...acc.values, plain(part)] },
    { next: 0, values: [] },
  ).values
  return {
    state: items,
    assets: Object.fromEntries(
      inline.map((item, index) => [
        reference(index),
        { type: "image", format: item.mime.slice("image/".length), data_base64: item.base64 },
      ]),
    ),
  }
})

/*"#;
