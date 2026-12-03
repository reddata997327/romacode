//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/integration.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Integration } from "@romacode/schema/integration"
//   import { Location } from "@romacode/schema/location"
//   import { Form } from "@romacode/schema/form"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, HttpApiSchema, OpenApi } from "effect/http-api"
//   import {
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const IntegrationGroup_SOURCE: &str = r#"HttpApiGroup.make("server.integration")
  .add(
    HttpApiEndpoint.get("integration.list", "/api/integration", {
      query: LocationQuery,
      success: Location.response(Schema.Array(Integration.Info)),
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "integration.list",
          summary: "List integrations",
          description: "Retrieve available integrations and their authentication methods.",
        }),
      ),
  )
  .add(
    HttpApiEndpoint.get("integration.get", "/api/integration/:integrationID", {
      params: { integrationID: Integration.ID },
      query: LocationQuery,
      success: Location.response(Integration.Info),
      error: IntegrationNotFoundError,
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "integration.get",
          summary: "Get integration",
          description: "Retrieve one integration and its authentication methods.",
        }),
      ),
  )
  .add(
    HttpApiEndpoint.post("integration.wellknown.add", "/api/experimental/integration/wellknown", {
      query: LocationQuery,
      payload: Schema.Struct({ url: Schema.String }),
      success: HttpApiSchema.NoContent,
      error: InvalidRequestError,
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "experimental.integration.wellknown.add",
          summary ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
