//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/decision.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import type { HttpClientResponse } from "effect/http"
//   import {
//   import {
//   import { Auth } from "./auth.js"
//   import { Endpoint } from "./endpoint.js"
//   import { RequestExecutor } from "./executor.js"
//   import { MediaProtocol } from "./media-protocol.js"
//   import { MediaRoute, type Execute } from "./media.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Protocol {
    pub id: String,
    pub name: String,
    pub inlineMedia: Option<bool>,
    pub body: String /* { readonly from: (request: DecisionRequest) => Effect.Effect<Record<string, unknown>, AIError> } */,
    pub response: String /* { */,
    pub decode: String /* ( */,
}
pub const protocol_SOURCE: &str = r#"(input: Protocol) => input"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Patch {
    pub id: Option<String>,
    pub provider: Option<String /* string | ProviderID */>,
    pub providerMetadataKey: Option<String>,
    pub endpoint: Option<String /* Endpoint.EndpointPatch<MediaProtocol.Body, DecisionRequest> */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Route {
    pub id: String,
    pub provider: ProviderID,
    pub providerMetadataKey: String,
    pub protocol: Protocol,
    pub endpoint: String /* Endpoint.Definition<MediaProtocol.Body, DecisionRequest> */,
    pub with: String /* (patch: Patch) => Route */,
    pub model: String /* <Options extends DecisionOptions = DecisionOptions>(input: { */,
    pub compatibility: Option<String /* DecisionModelCompatibility.Input */>,
    pub providerOptions: Option<ProviderOptions>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MakeInput {
    pub id: String,
    pub provider: String /* string | ProviderID */,
    pub protocol: Protocol,
    pub endpoint: String /* Endpoint.Definition<MediaProtocol.Body, DecisionRequest> */,
}
pub const make_SOURCE: &str = r#"(input: MakeInput): Route => {
  const provider = ProviderID.make(input.provider)
  const route: Omit<Route, "with" | "model"> = {
    id: input.id,
    provider,
    providerMetadataKey: input.providerMetadataKey ?? provider,
    protocol: input.protocol,
    endpoint: input.endpoint,
    auth: input.auth ?? Auth.none,
    ...mergeTransport(input),
  }
  return {
    ...route,
    with: (patch) =>
      make({
        ...route,
        ...patch,
        // A new provider gets its own metadata key unless the patch names one.
        providerMetadataKey:
          patch.providerMetadataKey ?? (patch.provider === undefined ? route.providerMetadataKey : undefined),
        endpoint: patch.endpoint === undefined ? route.endpoint : Endpoint.merge(route.endpoint, patch.endpoint),
        ...mergeTransport(route, patch),
      }),
    model: <Options extends DecisionOptions>(model: {
      readonly id: string
      readonly compatibility?: DecisionModelCompatibility.Input
      readonly providerOptions?: ProviderOptions
    }) => {
      const send = transport(route)
      return DecisionModel.make<Options>({
        id: model.id,
        provider,
        transport: mergeTransport(route),
        providerOptions: model.providerOptions,
        compatibility:
          model.compatibility === undefined ? undefined : DecisionModelCompatibility.make(model.compatibility),
        route: { id: route.id, generate: send },
      })
    },
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** One decision API: how a request becomes its JSON body and how its response becomes a `DecisionResponse`. */


/** Headers, timeouts and `http` overlays merge into the route's; every model of the route starts from them. */






// The HTTP plumbing (URL, query, auth, headers, `http` overlays, surrogate sanitizing) is the one media routes use.
const transport = (route: Omit<Route, "with" | "model">) => {
  const identity = MediaProtocol.identity({ id: route.id, name: route.protocol.name, provider: route.provider })
  const composed = MediaRoute.inline({
    protocol: MediaProtocol.inline<DecisionRequest, DecisionResponse>(identity, {
      body: {
        from: (request) => route.protocol.body.from(request).pipe(Effect.map((body) => MediaProtocol.json(body))),
      },
      response: {
        decode: (response, context) =>
          route.protocol.response.decode(response, {
            request: context.request,
            providerMetadataKey: route.providerMetadataKey,
          }),
      },
    }),
    endpoint: route.endpoint,
    auth: route.auth,
  })
  return Effect.fnUntraced(function* (request: DecisionRequest, execute: Execute) {
    if (!route.protocol.inlineMedia) return yield* composed.generate(request, execute)
    const timed = RequestExecutor.withTimeout(execute, mergeTransport(request.model.transport, request).http?.timeout)
    const input = yield* Effect.forEach(request.input, (part) => materialize(part, timed))
    return yield* composed.generate({ ...request, input }, execute)
  })
}

const materialize = (part: DecisionPart, execute: Execute) =>
  part.type === "media" && part.media.source.type === "url"
    ? part.media.materialize().pipe(
        Effect.provideService(RequestExecutor.Service, { execute }),
        Effect.map((media) => ({ ...part, media })),
      )
    : Effect.succeed(part)"#;
