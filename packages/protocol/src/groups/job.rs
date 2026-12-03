//! Rust counterpart of the TypeScript module `romacode/packages/protocol/src/groups/job.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Job } from "@romacode/schema/job"
//   import { Session } from "@romacode/schema/session"
//   import { Schema, SchemaGetter } from "effect"
//   import { HttpApiEndpoint, HttpApiSchema, OpenApi } from "effect/http-api"
//   import { InvalidRequestError, SessionNotFoundError } from "../errors.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ListQuery_SOURCE: &str = r#"Schema.Struct({
  sessionID: Schema.optional(Session.ID).annotate({
    description: "Filter to background jobs owned by this session.",
  }),
  kind: Schema.optional(Job.Kind).annotate({
    description: "Filter by background job kind.",
  }),
  status: Schema.optional(Job.Status).annotate({
    description: "Filter by job status (running, completed, error, or cancelled).",
  }),
  descendants: Schema.optional(BooleanFromString).annotate({
    description: "When sessionID is set, also include background jobs owned by child and nested subagent sessions.",
  }),
}).annotate({ identifier: "Job.ListQuery" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ListQuery = String /* typeof ListQuery.Type */; // original: type ListQuery = typeof ListQuery.Type
pub const JobEndpoints_SOURCE: &str = r#"[
  HttpApiEndpoint.get("job.list", "/api/experimental/job", {
    query: ListQuery,
    success: Schema.Struct({ data: Schema.Array(Job.Info) }),
    error: [InvalidRequestError, SessionNotFoundError],
  }).annotateMerge(
    OpenApi.annotations({
      identifier: "experimental.job.list",
      summary: "List background jobs",
      description:
        "List active and unconsumed background jobs, optionally filtered by owning session, descendants, or kind. Experimental: may change without compatibility guarantees.",
      transform: (operation) => ({ ...operation, tags: ["experimental"] }),
    }),
  ),
  HttpApiEndpoint.post("job.cancel", "/api/experimental/job/:id/cancel", {
    params: { id: Schema.String },
    success: HttpApiSchema.NoContent,
  }).annotateMerge(
    OpenApi.annotations({
      identifier: "experimental.job.cancel",
      summary: "Cancel background job",
      description:
        "Cancel a running background job, interrupting the work it started. Cancelling a job that already finished does nothing. Experimental: may change without compatibility guarantees.",
      transform: (operation) => ({ ...operation, tags: ["experimental"] }),
    }),
  ),
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const BooleanFromString = Schema.Literals(["true", "false"]).pipe(
  Schema.decodeTo(Schema.Boolean, {
    decode: SchemaGetter.transform((value) => value === "true"),
    encode: SchemaGetter.transform((value): "true" | "false" => (value ? "true" : "false")),
  }),
)

/** Lives in the `server.experimental` group (see `groups/experimental.ts`). */"#;
