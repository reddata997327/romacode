//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/route/embedding.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Effect } from "effect"
//   import type { HttpClientResponse } from "effect/http"
//   import {
//   import {
//   import { Auth } from "./auth.js"
//   import { Endpoint } from "./endpoint.js"
//   import { MediaProtocol } from "./media-protocol.js"
//   import { MediaRoute } from "./media.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Protocol {
    pub id: String,
    pub name: String,
    pub body: String /* { readonly from: (request: EmbeddingRequest) => Effect.Effect<Record<string, unknown>, AIError> } */,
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
    pub endpoint: Option<String /* Endpoint.EndpointPatch<MediaProtocol.Body, EmbeddingRequest> */>,
    pub maxValues: Option<f64>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Route {
    pub id: String,
    pub provider: ProviderID,
    pub providerMetadataKey: String,
    pub protocol: Protocol,
    pub endpoint: String /* Endpoint.Definition<MediaProtocol.Body, EmbeddingRequest> */,
    pub maxValues: Option<f64>,
    pub with: String /* (patch: Patch) => Route */,
    pub model: String /* <Options extends EmbeddingOptions = EmbeddingOptions>(input: { */,
    pub providerOptions: Option<ProviderOptions>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MakeInput {
    pub id: String,
    pub provider: String /* string | ProviderID */,
    pub protocol: Protocol,
    pub endpoint: String /* Endpoint.Definition<MediaProtocol.Body, EmbeddingRequest> */,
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
    maxValues: input.maxValues,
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
        maxValues: patch.maxValues ?? route.maxValues,
      }),
    model: <Options extends EmbeddingOptions>(model: {
      readonly id: string
      readonly providerOptions?: ProviderOptions
    }) =>
      EmbeddingModel.make<Options>({
        id: model.id,
        provider,
        transport: mergeTransport(route),
        providerOptions: model.providerOptions,
        route: { id: route.id, generate: split(route.maxValues, transport(route).generate) },
      }),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** One embedding API: how a request becomes its JSON body and how its response becomes an `EmbeddingResponse`. */


/** Headers, timeouts and `http` overlays merge into the route's; every model of the route starts from them. */






const CONCURRENCY = 4

/**
 * Splits a request whose values exceed `maxValues` and joins the parts: vectors in value order, `inputTokens` summed
 * when every part reports it, and each part's metadata in order under `providerMetadata[key].responses`.
 */
const split =
  (maxValues: number | undefined, generate: Generate): Generate =>
  (request, execute) => {
    if (maxValues === undefined || request.values.length <= maxValues) return generate(request, execute)
    const chunks = Array.from({ length: Math.ceil(request.values.length / maxValues) }, (_, index) =>
      request.values.slice(index * maxValues, (index + 1) * maxValues),
    )
    return Effect.forEach(chunks, (values) => generate({ ...request, values }, execute), {
      concurrency: CONCURRENCY,
    }).pipe(
      Effect.map((responses) => {
        const tokens = responses.map((response) => response.usage?.inputTokens)
        const keys = [...new Set(responses.flatMap((response) => Object.keys(response.providerMetadata ?? {})))]
        return new EmbeddingResponse({
          embeddings: responses.flatMap((response) => response.embeddings),
          usage: tokens.every((count) => count !== undefined)
            ? new EmbeddingUsage({ inputTokens: tokens.reduce((sum, count) => sum + count, 0) })
            : undefined,
          providerMetadata:
            keys.length === 0
              ? undefined
              : Object.fromEntries(
                  keys.map((key) => [
                    key,
                    { responses: responses.map((response) => response.providerMetadata?.[key] ?? {}) },
                  ]),
                ),
        })
      }),
    )
  }

type Generate = EmbeddingModel["route"]["generate"]

// The HTTP plumbing (URL, query, auth, headers, `http` overlays, surrogate sanitizing) is the one media routes use.
const transport = (route: Omit<Route, "with" | "model">) =>
  MediaRoute.inline({
    protocol: MediaProtocol.inline<EmbeddingRequest, EmbeddingResponse>(
      MediaProtocol.identity({ id: route.id, name: route.protocol.name, provider: route.provider }),
      {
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
      },
    ),
    endpoint: route.endpoint,
    auth: route.auth,
  })"#;
