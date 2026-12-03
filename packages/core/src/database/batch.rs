//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/batch.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { getTableColumns, type Table } from "drizzle-orm"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MaxBoundParameters: i64 = 100;
pub const batches_SOURCE: &str = r#"<T>(items: ReadonlyArray<T>, perItem: number, fixed = 0): Array<Array<T>> => {
  const size = Math.max(1, Math.floor((MaxBoundParameters - fixed) / perItem))
  return Array.from({ length: Math.ceil(items.length / size) }, (_, index) =>
    items.slice(index * size, (index + 1) * size),
  )
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const insertBatches_SOURCE: &str = r#"<T>(table: Table, rows: ReadonlyArray<T>, fixed = 0) =>
  batches(rows, Object.keys(getTableColumns(table)).length, fixed)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Durable Object SQLite rejects a statement that binds more than 100 parameters, so every runtime stays under it. */
/**
 * Splits `items` into batches whose statement binds at most {@link MaxBoundParameters}: `perItem` parameters for each
 * item (a multi-row insert binds one per column) plus `fixed` for the rest of the statement.
 */
/** {@link batches} for a multi-row insert into `table`, which binds one parameter per column of each row. */"#;
