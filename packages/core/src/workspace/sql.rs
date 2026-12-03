//! Rust counterpart of the TypeScript module `romacode/packages/core/src/workspace/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Workspace } from "@romacode/schema/workspace"
//   import { integer, sqliteTable, text } from "drizzle-orm/sqlite-core"
//   import type { WorkspaceDriver } from "./driver.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WorkspaceTable_SOURCE: &str = r#"sqliteTable("workspace", {
  id: text().$type<Workspace.ID>().primaryKey(),
  provider: text().notNull(),
  binding: text({ mode: "json" }).$type<WorkspaceDriver.Binding>(),
  created_at: integer().notNull(),
  last_used_at: integer().notNull(),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
