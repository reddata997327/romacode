//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/gemini-generate-content.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema, type Stream } from "effect"
//   import type { Tool } from "@romacode/schema/tool"
//   import { Media } from "../../media.js"
//   import { Framing } from "../../route/framing.js"
//   import type { MediaProtocol } from "../../route/media-protocol.js"
//   import {
//   import { knownString, ProviderShared } from "../shared.js"
//   import { MediaInput } from "./media-input.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SafetySetting_SOURCE: &str = r#"Schema.Struct({
  category: knownString<
    | "HARM_CATEGORY_UNSPECIFIED"
    | "HARM_CATEGORY_HATE_SPEECH"
    | "HARM_CATEGORY_DANGEROUS_CONTENT"
    | "HARM_CATEGORY_HARASSMENT"
    | "HARM_CATEGORY_SEXUALLY_EXPLICIT"
    | "HARM_CATEGORY_CIVIC_INTEGRITY"
  >(),
  threshold: knownString<
    | "HARM_BLOCK_THRESHOLD_UNSPECIFIED"
    | "BLOCK_LOW_AND_ABOVE"
    | "BLOCK_MEDIUM_AND_ABOVE"
    | "BLOCK_ONLY_HIGH"
    | "BLOCK_NONE"
    | "OFF"
  >(),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const chunk_SOURCE: &str = r#"<const Part extends Schema.Top>(part: Part) =>
  Schema.Struct({
    candidates: Schema.optional(
      Schema.Array(
        Schema.Struct({
          content: Schema.optional(Schema.Struct({ parts: Schema.optional(Schema.Array(part)) })),
          finishReason: Schema.optional(Schema.String),
        }),
      ),
    ),
    promptFeedback: Schema.optional(
      Schema.Struct({
        blockReason: Schema.optional(Schema.String),
        blockReasonMessage: Schema.optional(Schema.String),
      }),
    ),
    usageMetadata: Schema.optional(UsageMetadata),
    modelVersion: Schema.optional(Schema.String),
    responseId: Schema.optional(Schema.String),
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Metadata {
    pub usage: Option<UsageMetadata>,
    pub finishReason: Option<String>,
    pub modelVersion: Option<String>,
    pub responseId: Option<String>,
}
pub const track_SOURCE: &str = r#"<State extends Metadata>(state: State, chunk: Chunk): State => ({
  ...state,
  usage: chunk.usageMetadata ?? state.usage,
  finishReason: chunk.candidates?.[0]?.finishReason ?? state.finishReason,
  modelVersion: chunk.modelVersion ?? state.modelVersion,
  responseId: chunk.responseId ?? state.responseId,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const blocked_SOURCE: &str = r#"(name: string, chunk: Chunk, frame: string) => {
  const feedback = chunk.promptFeedback
  if (feedback?.blockReason === undefined) return undefined
  return new AIError({
    reason: new ContentPolicyError({
      message: `${name} blocked the request (${feedback.blockReason})${
        feedback.blockReasonMessage === undefined ? "" : `: ${feedback.blockReasonMessage}`
      }`,
      body: frame,
    }),
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const contentFiltered_SOURCE: &str = r#"(finishReason: string | undefined) =>
  finishReason !== undefined && CONTENT_FILTER_REASONS.has(finishReason)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const withheld_SOURCE: &str = r#"(name: string, chunk: Chunk, frame: string) => {
  const finishReason = chunk.candidates?.[0]?.finishReason
  if (!contentFiltered(finishReason)) return undefined
  return new AIError({
    reason: new ContentPolicyError({ message: `${name} withheld its output (${finishReason})`, body: frame }),
  })
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const usage_SOURCE: &str = r#"(usage: UsageMetadata | undefined): MediaUsage | undefined =>
  usage === undefined
    ? undefined
    : tokenUsage({
        input: usage.promptTokenCount,
        output: usage.candidatesTokenCount,
        total: ProviderShared.totalTokens(usage.promptTokenCount, usage.candidatesTokenCount, usage.totalTokenCount),
        details: { google: usage },
      })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const providerMetadata_SOURCE: &str = r#"(state: Metadata): ProviderMetadata => ({
  google: { finishReason: state.finishReason, modelVersion: state.modelVersion, responseId: state.responseId },
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const path_SOURCE: &str = r#"(model: string, mode: MediaProtocol.Mode) =>
  mode === "stream" ? `/models/${model}:streamGenerateContent?alt=sse` : `/models/${model}:generateContent`"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const frames_SOURCE: &str = r#"(bytes: Stream.Stream<Uint8Array, AIError>, mode: MediaProtocol.Mode) =>
  mode === "stream" ? Framing.sse.frame(bytes) : Framing.document.frame(bytes)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const toolMedia_SOURCE: &str = r#"(item: Tool.FileContent) =>
  item.mime.startsWith("video/") && item.uri.startsWith("gs://")
    ? Media.ref(PROVIDER, item.uri, item.mime)
    : ProviderShared.toolFileMedia(item).media"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const mediaPart_SOURCE: &str = r#"(
  route: string,
  asset: Media.Asset,
): Effect.Effect<
  | { readonly fileData: { readonly mimeType: string"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PROVIDER = ProviderID.make("google")

const UsageMetadata = Schema.Struct({
  promptTokenCount: Schema.optional(Schema.Number),
  candidatesTokenCount: Schema.optional(Schema.Number),
  totalTokenCount: Schema.optional(Schema.Number),
})
type UsageMetadata = Schema.Schema.Type<typeof UsageMetadata>

interface Chunk {
  readonly candidates?: ReadonlyArray<{ readonly finishReason?: string }>
  readonly promptFeedback?: { readonly blockReason?: string; readonly blockReasonMessage?: string }
  readonly usageMetadata?: UsageMetadata
  readonly modelVersion?: string
  readonly responseId?: string
}



const CONTENT_FILTER_REASONS = new Set([
  "IMAGE_SAFETY",
  "RECITATION",
  "SAFETY",
  "BLOCKLIST",
  "PROHIBITED_CONTENT",
  "SPII",
  "MODEL_ARMOR",
  "IMAGE_PROHIBITED_CONTENT",
  "IMAGE_RECITATION",
  "LANGUAGE",
])

/** Finish reasons for which Gemini stops output on safety or policy grounds. */
/** Callers check that the response produced no output: a policy stop after output is a partial result instead. */
// `generateContent` answers with one document shaped exactly like a streamed chunk, so it is a single frame.
 readonly fileUri: string } }
  | { readonly inlineData: { readonly mimeType: string; readonly data: string } },
  AIError
> => {
  const fileUri =
    asset.kind === "video" && asset.source.type === "url" && /^https?:\/\//i.test(asset.source.url)
      ? asset.source.url
      : MediaInput.refID(asset, PROVIDER)
  if (fileUri !== undefined) return Effect.succeed({ fileData: { mimeType: asset.mediaType, fileUri } })
  return ProviderShared.requireInlineMedia(route, asset).pipe(
    Effect.map((media) => ({ inlineData: { mimeType: media.mime, data: media.base64 } })),
  )
}"#;
