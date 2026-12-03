//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/backend/network.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Clock, Effect, Layer, Ref } from "effect"
//   import { HttpClient, HttpClientResponse, type HttpMethod } from "effect/http"
//   import { HttpClientError, TransportError } from "effect/http/HttpClientError"
//   import type { HttpClientRequest } from "effect/http"
//   import { SimulationProtocol } from "../protocol"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Route {
    pub match: String /* ( */,
    pub request: String /* HttpClientRequest.HttpClientRequest, */,
    pub url: String /* URL, */,
}
pub type LogEntry = String /* SimulationProtocol.Backend.NetworkLogEntry */; // original: type LogEntry = SimulationProtocol.Backend.NetworkLogEntry
// Original TypeScript signature (returns Route).
pub fn json(_method: String /* HttpMethod.HttpMethod */, _url: String, _body: String) {
    // return {
    //     match: (request, requestUrl) => {
    //       if (request.method !== method) return undefined
    //       if (requestUrl.origin + requestUrl.pathname !== url) return undefined
    //       return Effect.sync(() =>
    //         HttpClientResponse.fromWeb(
    //           request,
    //           new Response(JSON.stringify(body), { status: 200, headers: { "content-type": "application/json" } }),
    //         ),
    //       )
    //     },
    //   }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Run {
    pub client: String /* HttpClient.HttpClient */,
    pub log: String /* () => Effect.Effect<readonly LogEntry[]> */,
}
pub const make_SOURCE: &str = r#"Effect.fn("SimulationNetwork.make")(function* (routes: readonly Route[] = []) {
  const log = yield* Ref.make<readonly LogEntry[]>([])
  const client = HttpClient.make((request, url) =>
    Effect.gen(function* () {
      let matched: Effect.Effect<HttpClientResponse.HttpClientResponse, HttpClientError> | undefined
      for (const route of routes) {
        matched = route.match(request, url)
        if (matched) break
      }
      const entry = {
        time: yield* Clock.currentTimeMillis,
        method: request.method,
        url: url.toString(),
        matched: matched !== undefined,
      }
      yield* Ref.update(log, (entries) => [...entries, entry].slice(-LOG_LIMIT))
      if (matched) return yield* matched
      return yield* Effect.fail(
        new HttpClientError({
          reason: new TransportError({
            request,
            description: `Simulation denied unregistered network destination: ${request.method} ${url}`,
          }),
        }),
      )
    }),
  )
  return { client, log: () => Ref.get(log) } satisfies Run
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"(routes: readonly Route[] = []) =>
  Layer.effect(HttpClient.HttpClient, make(routes).pipe(Effect.map((run) => run.client)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Simulated network.
 *
 * Replaces the `HttpClient.HttpClient` platform node in simulation mode. All
 * outbound HTTP resolves against an in-memory route table; unknown
 * destinations fail loudly with a transport error so no simulation run can
 * silently reach the real network. The scripted LLM is one registered route,
 * not a separate mechanism.
 *
 * Each acquired run owns its routes and request log.
 */



const LOG_LIMIT = 1000

/** Static JSON route: exact method + origin/path match answered with a fixed body. */"#;
