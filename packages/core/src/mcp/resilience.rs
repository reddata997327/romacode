//! Rust counterpart of the TypeScript module `romacode/packages/core/src/mcp/resilience.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, gte, lt, lte, or, sql } from "drizzle-orm"
//   import { Clock, Effect, Schema } from "effect"
//   import { Database } from "../database/database.js"
//   import { KV } from "../kv.js"
//   import { KVTable } from "../kv/sql.js"
//   import type { McpClient } from "./client.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Retained {
    pub tools: String /* ReadonlyArray<McpClient.Tool> */,
    pub instructions: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Retry {
    pub failures: f64,
    pub retryAt: f64,
}
pub const nextRetry_SOURCE: &str = r#"(previous: Retry | undefined, now: number): Retry => {
  const failures = (previous?.failures ?? 0) + 1
  return {
    failures,
    retryAt: now + Math.min(BACKOFF_MS * 2 ** Math.min(failures - 1, 5), MAX_BACKOFF_MS),
  }
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SAVED_PREFIX: &str = "mcp/tools/";
pub const SAVED_TTL_MS_SOURCE: &str = r#"30 * 24 * 60 * 60 * 1000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const decodeSaved_SOURCE: &str = r#"Schema.decodeUnknownOption(SavedJson)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const encodeSaved_SOURCE: &str = r#"Schema.encodeSync(SavedJson)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const prune_SOURCE: &str = r#"Effect.fnUntraced(function* (database: Database.Interface) {
  const scannedAt = yield* Clock.currentTimeMillis
  const before = scannedAt - SAVED_TTL_MS
  const end = KV.prefixEnd(SAVED_PREFIX)
  yield* database.db
    .delete(KVTable)
    .where(
      and(
        gte(KVTable.key, SAVED_PREFIX),
        end === undefined ? undefined : lt(KVTable.key, end),
        // A save that lands after this scan updates time_updated and cannot be removed by it.
        lte(KVTable.time_updated, scannedAt),
        or(lt(KVTable.time_updated, before), sql`json_extract(${KVTable.value}, '$.updated') is null`),
      ),
    )
    .run()
    .pipe(Effect.orDie)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const BACKOFF_MS = 1_000
const MAX_BACKOFF_MS = 10_000

const Saved = Schema.Struct({
  updated: Schema.Number,
  instructions: Schema.optional(Schema.String),
  tools: Schema.Array(
    Schema.Struct({
      name: Schema.String,
      title: Schema.optional(Schema.String),
      description: Schema.optional(Schema.String),
      inputSchema: Schema.StructWithRest(
        Schema.Struct({
          type: Schema.Literal("object"),
          properties: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
          required: Schema.optional(Schema.mutable(Schema.Array(Schema.String))),
        }),
        [Schema.Record(Schema.String, Schema.Unknown)],
      ),
      outputSchema: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
      annotations: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
      execution: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
      _meta: Schema.optional(Schema.Record(Schema.String, Schema.Unknown)),
    }),
  ),
})
const SavedJson = Schema.toCodecJson(Saved)"#;
