//! Rust counterpart of the TypeScript module `romacode/packages/core/src/project/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { EffectDrizzleSqlite } from "../database/drizzle.js"
//   import { isNotNull, isNull, ne, or } from "drizzle-orm"
//   import { sqliteTable, text, integer, primaryKey } from "drizzle-orm/sqlite-core"
//   import { absoluteArrayColumn, absoluteColumn } from "../database/path.js"
//   import { Timestamps } from "../database/schema.sql.js"
//   import type { AbsolutePath } from "../schema.js"
//   import { ProjectSchema } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ProjectTable_SOURCE: &str = r#"sqliteTable("project", {
  id: text().$type<ProjectSchema.ID>().primaryKey(),
  worktree: absoluteColumn().notNull(),
  vcs: text().$type<ProjectSchema.Vcs["type"]>(),
  name: text(),
  icon_url: text(),
  icon_url_override: text(),
  icon_color: text(),
  ...Timestamps,
  time_initialized: integer(),
  time_active: integer()
    .notNull()
    .default(0)
    .$defaultFn(() => Date.now()),
  time_archived: integer(),
  sandboxes: absoluteArrayColumn().notNull(),
  commands: text({ mode: "json" }).$type<{ start?: string }>(),
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ProjectDirectoryTable_SOURCE: &str = r#"sqliteTable(
  "project_directory",
  {
    project_id: text()
      .$type<ProjectSchema.ID>()
      .notNull()
      .references(() => ProjectTable.id, { onDelete: "cascade" }),
    directory: absoluteColumn().notNull(),
    type: text().$type<"main" | "root" | "git_worktree">(),
    strategy: text(),
    time_created: integer()
      .notNull()
      .$default(() => Date.now()),
  },
  (table) => [primaryKey({ columns: [table.project_id, table.directory] })],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn upsertProject(_db: String /* DatabaseClient | Transaction */, _project: String /* { readonly id: ProjectSchema.ID; readonly canonical: AbsolutePath; readonly vcs?: ProjectSchema.Vcs } */) {
    // const vcs = project.vcs?.type
    //   return db
    //     .insert(ProjectTable)
    //     .values({ id: project.id, worktree: project.canonical, vcs, sandboxes: [] })
    //     .onConflictDoUpdate({
    //       target: ProjectTable.id,
    //       set: { vcs: vcs ?? null },
    //       setWhere: vcs ? or(isNull(ProjectTable.vcs), ne(ProjectTable.vcs, vcs)) : isNotNull(ProjectTable.vcs),
    //     })
    //     .run()
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DatabaseClient = EffectDrizzleSqlite.EffectSQLiteDatabase
type Transaction = Parameters<Parameters<DatabaseClient["transaction"]>[0]>[0]

/** @deprecated Use WorktreeTable from worktree/sql instead. */"#;
