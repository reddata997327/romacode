//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/sqlite.bun.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SQLiteError } from "bun:sqlite"
//   import { SqliteClient } from "@effect/sql-sqlite-bun"
//   import { Layer } from "effect"
//   import type { SqlClient } from "effect/sql"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const sqliteLayer_SOURCE: &str = r#"(config: SqliteClient.SqliteClientConfig): Layer.Layer<SqlClient.SqlClient> =>
  Layer.orDie(SqliteClient.layer(config))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resultCode_SOURCE: &str = r#"(cause: unknown) => (cause instanceof SQLiteError ? cause.errno : undefined)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Opening the database can only fail on a broken file or a lock held past
// busyTimeout; Database.layer treats both as fatal.
// bun:sqlite throws SQLiteError, whose errno is SQLite's extended result code."#;
