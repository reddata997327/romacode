//! Rust counterpart of the TypeScript module `romacode/packages/core/src/kv/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { sqliteTable, text } from "drizzle-orm/sqlite-core"
//   import { Timestamps } from "../database/schema.sql.js"
//   import type { KV } from "../kv.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const KVTable_SOURCE: &str = r#"sqliteTable("kv", {
  key: text().primaryKey(),
  value: text({ mode: "json" }).$type<KV.Value>().notNull(),
  ...Timestamps,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
