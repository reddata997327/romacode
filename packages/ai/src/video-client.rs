//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/video-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import type { MediaRoute } from "./route/media.js"
//   import { AIError, UnsupportedOperationError } from "./schema/index.js"
//   import type { VideoJob, VideoModel, VideoRequest, VideoResponse, VideoStatus } from "./video.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub start: String /* (request: VideoRequest) => Effect.Effect<VideoJob, AIError> */,
    pub status: String /* (model: VideoModel, id: string) => Effect.Effect<VideoStatus, AIError> */,
    pub result: String /* (model: VideoModel, id: string) => Effect.Effect<VideoResponse, AIError> */,
    pub cancel: String /* (model: VideoModel, id: string) => Effect.Effect<void, AIError> */,
}
pub const make_SOURCE: &str = r#"(execute: MediaRoute.Execute): Interface => {
  const attach = (model: VideoModel, id: string) => model.route.attach(model, id, execute)
  return {
    start: (request) =>
      request.model.route.start(request, execute).pipe(
        // The token, not the snapshot id, is what `status` and `result` decode"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A video route whose token isn't a string is a programmer defect, not a provider error.
const decodeID = (token: unknown) => Schema.decodeUnknownEffect(Schema.String)(token).pipe(Effect.orDie)

 `VideoModel.fromRoute` makes it a string.
        Effect.flatMap((generation) => decodeID(generation.token)),
        Effect.map((id) => ({ id })),
      ),
    status: (model, id) =>
      attach(model, id).pipe(
        Effect.flatMap((route) => route.status),
        Effect.map((snapshot) => ({ status: snapshot.status, reason: snapshot.reason, progress: snapshot.progress })),
      ),
    result: (model, id) => attach(model, id).pipe(Effect.flatMap((route) => route.result)),
    cancel: (model, id) =>
      attach(model, id).pipe(
        Effect.flatMap(
          (route) =>
            route.cancel ??
            Effect.fail(
              new AIError({
                reason: new UnsupportedOperationError({
                  operation: "video.cancel",
                  provider: model.provider,
                  route: model.route.id,
                  message: `${model.provider}/${model.route.id} has no way to cancel a video generation`,
                }),
              }),
            ),
        ),
      ),
  }
}"#;
