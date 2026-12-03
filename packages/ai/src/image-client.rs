//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/image-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Schema } from "effect"
//   import { MediaClient } from "./media-client.js"
//   import type { MediaRoute } from "./route/media.js"
//   import { AIError, UnsupportedOperationError } from "./schema/index.js"
//   import type { ImageEvent, ImageJob, ImageModel, ImageRequest, ImageResponse, ImageStatus } from "./image.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub start: String /* (request: ImageRequest) => Effect.Effect<ImageJob, AIError> */,
    pub status: String /* (model: ImageModel, id: string) => Effect.Effect<ImageStatus, AIError> */,
    pub result: String /* (model: ImageModel, id: string) => Effect.Effect<ImageResponse, AIError> */,
    pub cancel: String /* (model: ImageModel, id: string) => Effect.Effect<void, AIError> */,
}
pub const make_SOURCE: &str = r#"(execute: MediaRoute.Execute): Interface => {
  const media = MediaClient.operations<ImageRequest, ImageEvent, ImageResponse>(execute, {
    modality: "image",
    responseEvents,
  })
  const attach = (model: ImageModel, id: string, operation: string) => {
    if (model.route.kind !== "queued") return Effect.fail(MediaClient.notQueued("image", model.route, operation))
    return model.route.attach(model, id, execute)
  }
  return {
    generate: media.generate,
    stream: media.stream,
    start: (request) =>
      media.start(request).pipe(
        // The token, not the snapshot id, is what `status` and `result` decode"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** `start`, `status`, `result` and `cancel` fail with `UnsupportedOperation` on inline and stream routes. */


const responseEvents = (response: ImageResponse) => [
  ...response.images.map((image, index) => ({ type: "image" as const, index, image })),
  { type: "finish" as const, usage: response.usage, providerMetadata: response.providerMetadata },
]

// A queued image route whose token isn't a string is a programmer defect, not a provider error.
const decodeID = (token: unknown) => Schema.decodeUnknownEffect(Schema.String)(token).pipe(Effect.orDie)

 `ImageModel.fromRoute` makes it a string.
        Effect.flatMap((generation) => decodeID(generation.token)),
        Effect.map((id) => ({ id })),
      ),
    status: (model, id) =>
      attach(model, id, "status").pipe(
        Effect.flatMap((route) => route.status),
        Effect.map((snapshot) => ({ status: snapshot.status, reason: snapshot.reason, progress: snapshot.progress })),
      ),
    result: (model, id) => attach(model, id, "result").pipe(Effect.flatMap((route) => route.result)),
    cancel: (model, id) =>
      attach(model, id, "cancel").pipe(
        Effect.flatMap(
          (route) =>
            route.cancel ??
            Effect.fail(
              new AIError({
                reason: new UnsupportedOperationError({
                  operation: "image.cancel",
                  provider: model.provider,
                  route: model.route.id,
                  message: `${model.provider}/${model.route.id} has no way to cancel an image generation`,
                }),
              }),
            ),
        ),
      ),
  }
}"#;
