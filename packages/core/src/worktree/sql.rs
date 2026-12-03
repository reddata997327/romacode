//! Rust counterpart of the TypeScript module `romacode/packages/core/src/worktree/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { integer, primaryKey, sqliteTable, text } from "drizzle-orm/sqlite-core"
//   import type { Worktree } from "@romacode/schema/worktree"
//   import { absoluteColumn } from "../database/path.js"
//   import { ProjectSchema } from "../project/schema.js"
//   import { ProjectTable } from "../project/sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const WorktreeTable_SOURCE: &str = r#"sqliteTable(
  "worktree",
  {
    project_id: text()
      .$type<ProjectSchema.ID>()
      .notNull()
      .references(() => ProjectTable.id, { onDelete: "cascade" }),
    directory: absoluteColumn().notNull(),
    strategy: text().$type<Worktree.StrategyID>(),
    time_created: integer()
      .notNull()
      .$default(() => Date.now()),
  },
  (table) => [primaryKey({ columns: [table.project_id, table.directory] })],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
