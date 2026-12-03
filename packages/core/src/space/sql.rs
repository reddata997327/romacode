//! Rust counterpart of the TypeScript module `romacode/packages/core/src/space/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { sql } from "drizzle-orm"
//   import { index, integer, primaryKey, sqliteTable, text } from "drizzle-orm/sqlite-core"
//   import type { Space } from "@romacode/schema/space"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SpaceTable_SOURCE: &str = r#"sqliteTable(
  "space",
  {
    space: text().$type<Space.Name>().notNull(),
    key: text().$type<Space.Key>().notNull(),
    value: text().$type<Space.Value>(),
    revision: integer().$type<Space.Revision>().notNull(),
  },
  (table) => [
    primaryKey({ columns: [table.space, table.key] }),
    index("space_revision_idx").on(table.space, table.revision),
    index("space_live_idx")
      .on(table.space, table.revision)
      .where(sql`${table.value} is not null`),
    // `value` makes counting and purging a space's tombstones read the index alone.
    index("space_tombstone_idx")
      .on(table.space, table.revision, table.value)
      .where(sql`${table.value} is null`),
  ],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Client-defined state, separate from the server's own `kv` table: one row per key with the revision of its last
 * write. A deleted key keeps its row with a NULL value, so catch-up can report the deletion; each space keeps only its
 * newest tombstones, so its highest revision is never reissued.
 */"#;
