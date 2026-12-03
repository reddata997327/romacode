//! Rust counterpart of the TypeScript module `romacode/packages/util/src/effect/app-node-platform.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import * as NodeFileSystem from "@effect/platform-node/NodeFileSystem"
//   import * as NodePath from "@effect/platform-node/NodePath"
//   import { Effect, FileSystem, Layer, Path } from "effect"
//   import { FetchHttpClient, HttpClient } from "effect/http"
//   import { makeGlobalNode } from "./app-node.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const filesystem_SOURCE: &str = r#"makeGlobalNode({ service: FileSystem.FileSystem, layer: NodeFileSystem.layer, deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const path_SOURCE: &str = r#"makeGlobalNode({ service: Path.Path, layer: NodePath.layer, deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Fetch = String /* (input: Request | string | URL, init?: RequestInit) => Promise<Response> */; // original: type Fetch = (input: Request | string | URL, init?: RequestInit) => Promise<Response>
pub const fetchLayer_SOURCE: &str = r#"(fetch?: Fetch) =>
  Layer.effect(
    FetchHttpClient.Fetch,
    Effect.gen(function* () {
      // Bun's `typeof fetch` adds `preconnect`, which nothing here calls.
      return fetch ? (fetch as typeof globalThis.fetch) : yield* FetchHttpClient.Fetch
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpFetch_SOURCE: &str = r#"makeGlobalNode({ service: FetchHttpClient.Fetch, layer: fetchLayer(), deps: [] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const httpClient_SOURCE: &str = r#"makeGlobalNode({
  service: HttpClient.HttpClient,
  layer: Layer.effect(
    HttpClient.HttpClient,
    Effect.gen(function* () {
      const fetch = yield* FetchHttpClient.Fetch
      const client = yield* HttpClient.HttpClient.pipe(Effect.provide(FetchHttpClient.layer))
      return HttpClient.transformResponse(client, Effect.provideService(FetchHttpClient.Fetch, fetch))
    }),
  ),
  deps: [httpFetch],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Deep imports: the @effect/platform-node barrel eagerly pulls in undici,
// ioredis, and node:sqlite, which runtimes such as workerd cannot load.





// `RequestInfo | URL`, spelled out because not every runtime declares `RequestInfo` globally.
/**
 * The fetch behind `httpClient`, AI SDK providers and remote MCP servers: `fetch` when given, so an embedder can route requests through
 * e.g. a Service Binding, otherwise the `FetchHttpClient.Fetch` in scope when the graph is built.
 */
// Provided per request, so a caller's context can't swap `httpFetch` for another fetch."#;
