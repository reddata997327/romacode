//! Rust counterpart of the TypeScript module `romacode/packages/core/src/job/sql.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { index, sqliteTable, text } from "drizzle-orm/sqlite-core"
//   import { Timestamps } from "../database/schema.sql.js"
//   import type { Job } from "../job.js"
//   import type { SessionMessage } from "../session/message.js"
//   import type { SessionSchema } from "../session/schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const JobTable_SOURCE: &str = r#"sqliteTable(
  "job",
  {
    notification_id: text().$type<SessionMessage.ID>().primaryKey(),
    id: text().notNull(),
    session_id: text().$type<SessionSchema.ID>().notNull(),
    child_session_id: text().$type<SessionSchema.ID>(),
    kind: text().notNull(),
    title: text(),
    status: text().$type<Job.Status>().notNull(),
    output: text(),
    error: text(),
    recovery: text({ mode: "json" }).$type<Job.Recovery>().notNull(),
    ...Timestamps,
  },
  (table) => [
    index("job_session_idx").on(table.session_id),
    index("job_child_session_idx").on(table.child_session_id),
    index("job_id_idx").on(table.id),
  ],
)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
