//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/embedding-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import type { EmbeddingModel, EmbeddingOptions, EmbeddingRequest, EmbeddingResponse } from "./embedding.js"
//   import type { RequestExecutor } from "./route/executor.js"
//   import { AIError, InvalidProviderOutputError } from "./schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Execute = String /* RequestExecutor.Interface["execute"] */; // original: type Execute = RequestExecutor.Interface["execute"]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub generate: String /* <Options extends EmbeddingOptions>( */,
    pub request: String /* EmbeddingRequest<EmbeddingModel<Options>>, */,
}
pub const make_SOURCE: &str = r#"(execute: Execute): Interface => ({
  generate: Effect.fnUntraced(function* (request) {
    const route = request.model.route
    const response = yield* route.generate(request, execute)
    if (response.embeddings.length === request.values.length) return response
    return yield* new AIError({
      reason: new InvalidProviderOutputError({
        route: route.id,
        message: `Expected ${request.values.length} embeddings, got ${response.embeddings.length}`,
      }),
    })
  }),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
