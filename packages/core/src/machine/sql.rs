//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { integer, sqliteTable, text, uniqueIndex } from "drizzle-orm/sqlite-core"
//   import type { Environment } from "../environment/index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MachineTable_SOURCE: &str = r#"sqliteTable(
  "machine",
  {
    id: text().$type<Environment.ID>().primaryKey(),
    /** The machine's public key, base64url, once it has joined. Null until then. */
    key: text(),
    time_created: integer().notNull(),
  },
  (table) => [uniqueIndex("machine_key_idx").on(table.key)],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
