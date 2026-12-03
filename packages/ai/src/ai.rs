//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/ai.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Effect, Layer, Stream } from "effect"
//   import { DecisionClient } from "./decision-client.js"
//   import { EmbeddingClient } from "./embedding-client.js"
//   import { ImageClient } from "./image-client.js"
//   import { MediaClient } from "./media-client.js"
//   import { textOperations, type StreamOptions, type TextOperations } from "./route/client.js"
//   import { RequestExecutor } from "./route/executor.js"
//   import type { AIError, StreamEvent, LLMRequest, TextResponse } from "./schema/index.js"
//   import type { SpeechEvent, SpeechRequest, SpeechResponse } from "./speech.js"
//   import type { TranscriptionEvent, TranscriptionRequest, TranscriptionResponse } from "./transcription.js"
//   import { VideoClient } from "./video-client.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub image: String /* ImageClient.Interface */,
    pub video: String /* VideoClient.Interface */,
    pub speech: String /* MediaClient.Interface<SpeechRequest, SpeechEvent, SpeechResponse> */,
    pub transcription: String /* MediaClient.Interface<TranscriptionRequest, TranscriptionEvent, TranscriptionResponse> */,
    pub decision: String /* DecisionClient.Interface */,
    pub embedding: String /* EmbeddingClient.Interface */,
}
#[derive(Debug, Clone, Default)]
pub struct AIService {
}

impl AIService {
}
pub const Service_SOURCE: &str = r#"AIService"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Service = AIService; // original: type Service = AIService
pub const layer_SOURCE: &str = r#"Layer.effect(
  Service,
  Effect.gen(function* () {
    const executor = yield* RequestExecutor.Service
    return Service.of({
      ...textOperations(executor),
      image: ImageClient.make(executor.execute),
      video: VideoClient.make(executor.execute),
      speech: MediaClient.operations<SpeechRequest, SpeechEvent, SpeechResponse>(executor.execute, {
        modality: "speech",
        responseEvents: (response) => [
          ...(response.timestamps === undefined ? [] : [{ type: "timestamps" as const, items: response.timestamps }]),
          {
            type: "finish" as const,
            audio: response.audio,
            usage: response.usage,
            providerMetadata: response.providerMetadata,
          },
        ],
      }),
      transcription: MediaClient.operations<TranscriptionRequest, TranscriptionEvent, TranscriptionResponse>(
        executor.execute,
        {
          modality: "transcription",
          responseEvents: (response) => [{ type: "finish" as const, ...response }],
        },
      ),
      decision: DecisionClient.make(executor.execute),
      embedding: EmbeddingClient.make(executor.execute),
    })
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layerWith_SOURCE: &str = r#"<E, R>(executor: Layer.Layer<RequestExecutor.Service, E, R>) =>
  layer.pipe(Layer.provideMerge(executor))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const fetchLayer_SOURCE: &str = r#"layerWith(RequestExecutor.fetchLayer)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Services = String /* Layer.Success<typeof fetchLayer> */; // original: type Services = Layer.Success<typeof fetchLayer>
pub const stream_SOURCE: &str = r#"(request: LLMRequest, options?: StreamOptions): Stream.Stream<StreamEvent, AIError, Service> =>
  Stream.unwrap(Service.useSync((ai) => ai.stream(request, options)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const generate_SOURCE: &str = r#"(request: LLMRequest, options?: StreamOptions): Effect.Effect<TextResponse, AIError, Service> =>
  Service.use((ai) => ai.generate(request, options))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Every operation: text (`stream`, `generate`, `compact`) at the top, media grouped by modality. */



/** `AI` over `executor`, which stays in the output so `asset.bytes()` and `Media.write` resolve. */
/** `layerWith(RequestExecutor.fetchLayer)`: the one layer most programs need. */
/** Stream a prepared `LLMRequest` through the `AI` service. */
/** Generate a prepared `LLMRequest` through the `AI` service. */"#;
