//! Rust counterpart of the TypeScript module `romacode/packages/httpapi-codegen/test/fixture.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { HttpApi, HttpApiEndpoint, HttpApiGroup, HttpApiSchema } from "effect/http-api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default)]
pub struct Missing {
}

impl Missing {
}
pub const Api_SOURCE: &str = r#"HttpApi.make("fixture")
  .add(
    HttpApiGroup.make("session")
      .add(HttpApiEndpoint.get("health", "/session/health", { success: Schema.String }))
      .add(
        HttpApiEndpoint.get("list", "/session", {
          query: { archived: Schema.optional(Schema.Boolean) },
          success: Schema.Array(Schema.String),
        }),
      )
      .add(
        HttpApiEndpoint.get("get", "/session/:sessionID", {
          params: { sessionID: Schema.String },
          success: Schema.Struct({ data: Schema.String }),
          error: Missing.pipe(HttpApiSchema.status(404)),
        }),
      )
      .add(
        HttpApiEndpoint.post("interrupt", "/session/:sessionID/interrupt", {
          params: { sessionID: Schema.String },
          success: HttpApiSchema.NoContent,
        }),
      )
      .add(
        HttpApiEndpoint.post("configure", "/session/:sessionID/configure", {
          params: { sessionID: Schema.String },
          query: { dryRun: Schema.optional(Schema.Boolean) },
          headers: { traceID: Schema.String },
          payload: Schema.Union([
            Schema.Struct({ type: Schema.Literal("local"), command: Schema.Array(Schema.String) }),
            Schema.Struct({ type: Schema.Literal("remote"), url: Schema.String }),
          ]),
          success: Schema.String,
        }),
      ),
  )
  .add(
    HttpApiGroup.make("event").add(
      HttpApiEndpoint.get("subscribe", "/event", {
        success: HttpApiSchema.StreamSse({ data: Schema.Struct( ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
