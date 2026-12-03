//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/media-client.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect, Stream } from "effect"
//   import { resultEvents, type AwaitOptions, type Generation, type Observation } from "./generation.js"
//   import type { MediaRoute } from "./route/media.js"
//   import { AIError, UnsupportedOperationError, type ProviderID } from "./schema/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoutedRequest {
    pub model: String /* MediaRoute.MediaRequest["model"] & { readonly route: MediaRoute.AnyRoute<Self, Event, Response> } */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub generate: String /* (request: Req, options?: AwaitOptions) => Effect.Effect<Response, AIError> */,
    pub stream: String /* (request: Req, options?: AwaitOptions) => Stream.Stream<Event | Observation, AIError> */,
    pub start: String /* (request: Req) => Effect.Effect<Generation<Response>, AIError> */,
    pub resume: String /* (model: Req["model"], token: unknown) => Effect.Effect<Generation<Response>, AIError> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Input {
    pub modality: String,
    pub responseEvents: String /* (response: Response) => ReadonlyArray<Event> */,
}
pub const notQueued_SOURCE: &str = r#"(
  modality: string,
  route: { readonly provider: ProviderID"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const operations_SOURCE: &str = r#"<Req extends RoutedRequest<Req, Event, Response>, Event, Response>(
  execute: MediaRoute.Execute,
  input: Input<Event, Response>,
): Interface<Req, Event, Response> => {
  const start = (request: Req) => {
    const route = request.model.route
    if (route.kind !== "queued") return Effect.fail(notQueued(input.modality, route, "start"))
    return route.start(request, execute)
  }
  return {
    start,
    resume: (model, token) => {
      if (model.route.kind !== "queued") return Effect.fail(notQueued(input.modality, model.route, "resume"))
      return model.route.resume(model, token, execute)
    },
    generate: (request, options) => {
      const route = request.model.route
      if (route.kind !== "queued") return route.generate(request, execute)
      return start(request).pipe(Effect.flatMap((generation) => generation.await(options)))
    },
    stream: (request, options) => {
      const route = request.model.route
      if (route.kind === "stream") return route.stream(request, execute)
      if (route.kind === "queued")
        return Stream.unwrap(
          start(request).pipe(Effect.map((generation) => resultEvents(generation, input.responseEvents, options))),
        )
      return Stream.fromIterableEffect(Effect.map(route.generate(request, execute), input.responseEvents))
    },
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A media request whose model carries the route that executes it. */


/** `start` and `resume` fail with `UnsupportedOperation` on inline and stream routes. */




/** `${modality}.${operation}` on a route that is not queued. */
 readonly id: string },
  operation: string,
) =>
  new AIError({
    reason: new UnsupportedOperationError({
      operation: `${modality}.${operation}`,
      provider: route.provider,
      route: route.id,
      message: `${route.provider}/${route.id} is not a queued route; use generate or stream`,
    }),
  })

/** One modality's operations over an executor, dispatching each request on its route's `kind`. */"#;
