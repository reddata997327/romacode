//! Rust counterpart of the TypeScript module `romacode/packages/core/test/lib/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Context, Deferred, Effect, Layer } from "effect"
//   import { HttpClientError, HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Bus } from "@romacode/core/bus"
//   import { KV } from "@romacode/core/kv"
//   import { WebSearch } from "@romacode/core/websearch"
//   import type { Session } from "@romacode/schema/session"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub queries: Vec<String /* readonly WebSearch.Input */>,
    pub sessionIDs: Vec<String /* readonly (Session.ID | undefined) */>,
    pub wait: String /* (count: number) => Effect.Effect<void> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub fn httpError(_status___429: String, _retryAfter: String, _url____https___search_example_com_: String) {
    // const request = HttpClientRequest.post(url)
    //   return new HttpClientError.HttpClientError({
    //     reason: new HttpClientError.StatusCodeError({
    //       request,
    //       response: HttpClientResponse.fromWeb(
    //         request,
    //         new Response(null, { status, headers: retryAfter === undefined ? {} : { "Retry-After": retryAfter } }),
    //       ),
    //     }),
    //   })
}
pub const layer_SOURCE: &str = r#"Layer.effectContext(
  Effect.gen(function* () {
    const context = yield* Layer.build(AppNodeBuilder.build(LayerNode.group([WebSearch.node, Bus.node, KV.node])))
    const websearch = Context.get(context, WebSearch.Service)
    const queries: WebSearch.Input[] = []
    const sessionIDs: (Session.ID | undefined)[] = []
    let started = yield* Deferred.make<void>()
    const wait = (count: number): Effect.Effect<void> =>
      Effect.suspend(() =>
        queries.length >= count ? Effect.void : Deferred.await(started).pipe(Effect.andThen(() => wait(count))),
      )
    const test = Service.of({
      ...websearch,
      queries,
      sessionIDs,
      wait,
      query: Effect.fnUntraced(function* (input, options) {
        queries.push({ ...input })
        sessionIDs.push(options?.sessionID)
        const previous = started
        started = yield* Deferred.make<void>()
        yield* Deferred.succeed(previous, undefined)
        return yield* websearch.query(input, options)
      }),
    })
    return Context.add(context, WebSearch.Service, test).pipe(Context.add(Service, test))
  }),
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// No providers are installed: tests register local executors through transform.
// The normal Bus and KV implementations use the default in-memory database."#;
