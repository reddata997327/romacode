//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/google-embed-content.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { EmbeddingResponse, EmbeddingUsage, type EmbeddingRequest } from "../embedding.js"
//   import { EmbeddingRoute } from "../route/embedding.js"
//   import { Endpoint } from "../route/endpoint.js"
//   import { MediaProtocol } from "../route/media-protocol.js"
//   import { mergeJsonRecords, type AIError, type OpenString } from "../schema/index.js"
//   import { GeminiGenerateContent } from "./utils/gemini-generate-content.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const DEFAULT_BASE_URL: &str = "https://generativelanguage.googleapis.com/v1beta";
pub const MAX_BATCH: i64 = 100;
pub type TaskType = String /* OpenString<
  | "RETRIEVAL_QUERY"
  | "RETRIEVAL_DOCUMENT"
  | "SEMANTIC_SIMILARITY"
  | "CLASSIFICATION"
  | "CLUSTERING"
  | "QUESTION_ANSWERING"
  | "FACT_VERIFICATION"
  | "CODE_RETRIEVAL_QUERY"
> */; // original: type TaskType = OpenString<
  | "RETRIEVAL_QUERY"
  | "RETRIEVAL_DOCUMENT"
  | "SEMANTIC_SIMILARITY"
  | "CLASSIFICATION"
  | "CLUSTERING"
  | "QUESTION_ANSWERING"
  | "FACT_VERIFICATION"
  | "CODE_RETRIEVAL_QUERY"
>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OptionsInput {
    pub taskType: Option<TaskType>,
    pub title: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VertexOptionsInput {
    pub autoTruncate: Option<bool>,
    pub documentOcr: Option<bool>,
    pub audioTrackExtraction: Option<bool>,
}
pub const protocol_SOURCE: &str = r#"EmbeddingRoute.protocol({
  id: ID,
  name: NAME,
  body: {
    from: Effect.fn("GoogleEmbedContent.fromRequest")(function* (request: EmbeddingRequest) {
      const contents = yield* Effect.forEach(request.values, content)
      const fields = config(request)
      return (
        mergeJsonRecords(
          { requests: contents.map((item) => ({ model: `models/${request.model.id}`, content: item, ...fields })) },
          request.http?.body,
        ) ?? {}
      )
    }),
  },
  response: {
    decode: Effect.fn("GoogleEmbedContent.decodeResponse")(function* (response, context) {
      const output = yield* decodeBatch(response)
      return new EmbeddingResponse({
        embeddings: output.value.embeddings.map((item) => item.values),
        usage: usage(output.value.usageMetadata),
        providerMetadata: {
          [context.providerMetadataKey]:
            output.value.usageMetadata === undefined ? {} : { usageMetadata: output.value.usageMetadata },
        },
      })
    }),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const vertexProtocol_SOURCE: &str = r#"EmbeddingRoute.protocol({
  id: "google-vertex-embed-content",
  name: "Google Vertex embedContent",
  body: {
    from: Effect.fn("GoogleEmbedContent.vertexFromRequest")(function* (request: EmbeddingRequest) {
      const contents = yield* Effect.forEach(request.values, content)
      const fields = config(request)
      return (
        mergeJsonRecords(
          {
            content: contents[0],
            ...(Object.keys(fields).length === 0 ? {} : { embedContentConfig: fields }),
          },
          request.http?.body,
        ) ?? {}
      )
    }),
  },
  response: {
    decode: Effect.fn("GoogleEmbedContent.vertexDecodeResponse")(function* (response, context) {
      const output = yield* decodeSingle(response)
      return new EmbeddingResponse({
        embeddings: [output.value.embedding.values],
        usage: usage(output.value.usageMetadata),
        providerMetadata: {
          [context.providerMetadataKey]: {
            ...(output.value.usageMetadata === undefined ? {} : { usageMetadata: output.value.usageMetadata }),
            ...(output.value.truncated === undefined ? {} : { truncated: output.value.truncated }),
          },
        },
      })
    }),
  },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const route_SOURCE: &str = r#"EmbeddingRoute.make({
  id: ID,
  provider: "google",
  protocol,
  endpoint: Endpoint.path(({ request }) => `/models/${request.model.id}:batchEmbedContents`, {
    baseURL: DEFAULT_BASE_URL,
  }),
  maxValues: MAX_BATCH,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const GoogleEmbedContent_SOURCE: &str = r#"{
  protocol,
  vertexProtocol,
  route,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ID = "google-embed-content"
const NAME = "Google embedContent"
/** `batchEmbedContents` takes at most 100 requests. */
/**
 * Per-value embedding fields, sent with each value. `taskType` replaces the one `inputType` maps to; Gemini Embedding 2
 * ignores task types and documents task prefixes in the text instead (`task: search result | query: …`).
 */


/** Vertex `embedContentConfig` fields; Vertex alone takes `autoTruncate`, `documentOcr` and `audioTrackExtraction`. */


const Values = Schema.Struct({ values: Schema.Array(Schema.Number) })

const UsageMetadata = Schema.StructWithRest(Schema.Struct({ promptTokenCount: Schema.optional(Schema.Number) }), [
  Schema.Record(Schema.String, Schema.Unknown),
])

const BatchResponse = Schema.Struct({
  embeddings: Schema.Array(Values),
  usageMetadata: Schema.optional(UsageMetadata),
})

const SingleResponse = Schema.Struct({
  embedding: Values,
  usageMetadata: Schema.optional(UsageMetadata),
  truncated: Schema.optional(Schema.Boolean),
})

const TASK_TYPES = { query: "RETRIEVAL_QUERY", document: "RETRIEVAL_DOCUMENT" } as const

// Each value is its own content: several parts in one content embed into one aggregated vector.
const content = (value: EmbeddingRequest["values"][number]): Effect.Effect<{ readonly parts: [unknown] }, AIError> =>
  typeof value === "string"
    ? Effect.succeed({ parts: [{ text: value }] })
    : GeminiGenerateContent.mediaPart(NAME, value).pipe(Effect.map((part) => ({ parts: [part] })))

const config = (request: EmbeddingRequest) => ({
  ...(request.inputType === undefined ? {} : { taskType: TASK_TYPES[request.inputType] }),
  ...(request.dimensions === undefined ? {} : { outputDimensionality: request.dimensions }),
  ...request.providerOptions,
})

const identity = MediaProtocol.identity({ id: ID, name: NAME, provider: "google" })
const decodeBatch = identity.decodeJson(BatchResponse)
const decodeSingle = identity.decodeJson(SingleResponse)

const usage = (metadata: Schema.Schema.Type<typeof UsageMetadata> | undefined) =>
  metadata?.promptTokenCount === undefined ? undefined : new EmbeddingUsage({ inputTokens: metadata.promptTokenCount })

/** Gemini API `batchEmbedContents`: one request per value, so every value gets its own vector. */
/**
 * Vertex `embedContent`: one content per request, with options under `embedContentConfig`. Routes using it set
 * `maxValues: 1`.
 */"#;
