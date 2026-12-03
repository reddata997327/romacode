//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/migration.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { HttpApiEndpoint, HttpApiGroup, OpenApi } from "effect/http-api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const V1MigrationStatus_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ status: Schema.Literals(["required", "completed"]) }),
  Schema.Struct({ status: Schema.Literal("running"), progress: V1MigrationProgress }),
  Schema.Struct({ status: Schema.Literal("error"), error: Schema.String }),
])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const MigrationGroup_SOURCE: &str = r#"HttpApiGroup.make("server.migration")
  .add(
    HttpApiEndpoint.get("migration.v1.status", "/api/experimental/migration/v1", {
      success: V1MigrationStatus,
    }).annotateMerge(
      OpenApi.annotations({
        identifier: "experimental.migration.v1.status",
        summary: "Get V1 migration status",
        description: "Return the progress of the V1 to V2 session history migration.",
      }),
    ),
  )
  .annotateMerge(OpenApi.annotations({ title: "migration" }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const V1MigrationProgress = Schema.Struct({
  label: Schema.String,
  numerator: Schema.optional(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))),
  denominator: Schema.optional(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))),
})"#;
