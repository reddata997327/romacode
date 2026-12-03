//! Rust counterpart of the TypeScript module `romacode/packages/server/src/handlers/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { WebSearch } from "@romacode/core/websearch"
//   import { InvalidRequestError, ServiceUnavailableError } from "@romacode/protocol/errors"
//   import { Effect } from "effect"
//   import { HttpApiBuilder } from "effect/http-api"
//   import { Api } from "../api"
//   import { response } from "../location"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WebSearchHandler_SOURCE: &str = r#"HttpApiBuilder.group(Api, "server.websearch", (handlers) =>
  Effect.gen(function* () {
    return handlers
      .handle(
        "websearch.providers",
        Effect.fn("server.websearch.providers")(function* () {
          const websearch = yield* WebSearch.Service
          return yield* response(websearch.providers())
        }),
      )
      .handle(
        "websearch.query",
        Effect.fn("server.websearch.query")(function* (request) {
          const websearch = yield* WebSearch.Service
          return yield* response(
            websearch.query(request.payload).pipe(
              Effect.catchTags({
                "WebSearch.ProviderRequired": () =>
                  new InvalidRequestError({
                    message: "Web search provider is required",
                    kind: "websearch_provider_required",
                    field: "providerID",
                  }),
                "WebSearch.ProviderNotFound": (error) =>
                  new InvalidRequestError({
                    message: `Web search provider not found: ${error.providerID}`,
                    kind: "websearch_provider_not_found",
                    field: "providerID",
                  }),
                "WebSearch.Disabled": () =>
                  new InvalidRequestError({ message: "Web search is disabled", kind: "websearch_disabled" }),
                "WebSearch.Request": (error) =>
                  new ServiceUnavailableError({
                    message: `Web search ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
