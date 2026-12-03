//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/websearch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Location } from "@romacode/schema/location"
//   import { WebSearch } from "@romacode/schema/websearch"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, OpenApi } from "effect/http-api"
//   import { InvalidRequestError, ServiceUnavailableError } from "../errors.js"
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WebSearchGroup_SOURCE: &str = r#"HttpApiGroup.make("server.websearch")
  .add(
    HttpApiEndpoint.get("websearch.providers", "/api/websearch/provider", {
      query: LocationQuery,
      success: Location.response(Schema.Array(WebSearch.Provider)),
      error: ServiceUnavailableError,
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "websearch.providers",
          summary: "List web search providers",
          description: "Return the registered web search providers.",
        }),
      ),
  )
  .add(
    HttpApiEndpoint.post("websearch.query", "/api/websearch", {
      query: LocationQuery,
      payload: Schema.Struct(WebSearch.Input.fields),
      success: Location.response(WebSearch.Response),
      error: [InvalidRequestError, ServiceUnavailableError],
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "websearch.query",
          summary: "Search the web",
          description:
            "Run one web search through the selected provider. Specify a provider to override the configured default.",
        }),
      ),
  )
  .annotateMerge(
    OpenApi.annotations({
      title: "websearch",
      description: "Location-scoped web search routes.",
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
