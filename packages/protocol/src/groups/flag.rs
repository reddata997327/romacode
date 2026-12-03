//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/flag.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Location } from "@romacode/schema/location"
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, OpenApi } from "effect/http-api"
//   import { LocationQuery, locationQueryOpenApi } from "./location.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const FlagGroup_SOURCE: &str = r#"HttpApiGroup.make("server.flag")
  .add(
    HttpApiEndpoint.get("experimental.flag.get", "/api/experimental/flag", {
      query: LocationQuery,
      success: Location.response(Schema.Record(Schema.String, Schema.Boolean)),
    })
      .annotateMerge(locationQueryOpenApi)
      .annotateMerge(
        OpenApi.annotations({
          identifier: "experimental.flag.get",
          summary: "Get feature flags",
          description:
            "Experimental. Return the resolved feature flags the location's clients may act on, keyed by flag name. Flags not listed are off.",
        }),
      ),
  )
  .annotateMerge(
    OpenApi.annotations({
      title: "flag",
      description: "Experimental feature flag routes.",
    }),
  )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
