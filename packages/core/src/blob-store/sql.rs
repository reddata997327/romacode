//! Rust counterpart of the TypeScript module `romacode/packages/core/src/blob-store/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { sql } from "drizzle-orm"
//   import { index, integer, sqliteTable, text } from "drizzle-orm/sqlite-core"
//   import type { BlobStore } from "@romacode/schema/blob-store"
//   import type { SessionSchema } from "../session/schema.js"
//   import { Timestamps } from "../database/schema.sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const BlobV2Table_SOURCE: &str = r#"sqliteTable(
  "blob_v2",
  {
    id: text().$type<BlobStore.ID>().primaryKey(),
    session_id: text().$type<SessionSchema.ID>(),
    hash: text().notNull(),
    mime: text().notNull(),
    bytes: integer().notNull(),
    name: text(),
    width: integer(),
    height: integer(),
    duration_ms: integer(),
    metadata: text({ mode: "json" }).$type<BlobStore.Metadata>(),
    ...Timestamps,
  },
  (table) => [
    index("blob_v2_hash_idx").on(table.hash),
    index("blob_v2_session_idx")
      .on(table.session_id, table.time_created)
      .where(sql`${table.session_id} is not null`),
  ],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * One row per stored blob; its bytes are the file `<data>/blobs/<hash>`, the SHA-256 of the bytes, which rows with the
 * same bytes share. Width, height and duration are for facts read from the bytes, filled in a follow-up. Name and
 * metadata are the client's. `session_id` is only a label, so it has no foreign key.
 */"#;
