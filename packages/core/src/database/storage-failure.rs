//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/storage-failure.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { resultCode } from "#sqlite"
//   import { EffectDrizzleQueryError } from "drizzle-orm/effect-core/errors"
//   import { Cause } from "effect"
//   import { isSqlError, type SqlError } from "effect/sql/SqlError"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn message(_cause: String /* Cause.Cause<unknown> */) {
    // return sqlErrors(cause)
    //     .map(fromSqlError)
    //     .find((found) => found !== undefined)
}
pub fn fromSqlError(_error: SqlError) {
    // const code = resultCode(error.reason.cause)
    //   // An extended result code (SQLITE_IOERR_WRITE) keeps its primary code in the low byte.
    //   return code === undefined ? undefined : messages.get(code & 0xff)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// SQLite primary result codes that mean storage itself can't be used, as opposed to a bad statement or a constraint,
// each with a message that doesn't name the database engine, since callers only know about "storage". BUSY and LOCKED
// only surface once a write has already waited out `busy_timeout`, so the write is lost just like on a full disk.
const messages = new Map([
  [5, "Storage is in use by another process"], // SQLITE_BUSY
  [6, "Storage is in use by another process"], // SQLITE_LOCKED
  [8, "Storage is read-only"], // SQLITE_READONLY
  [10, "Storage couldn't be read or written"], // SQLITE_IOERR
  [11, "Storage is damaged"], // SQLITE_CORRUPT
  [13, "Storage is full"], // SQLITE_FULL
  [14, "Storage couldn't be opened"], // SQLITE_CANTOPEN
  [26, "Storage is damaged"], // SQLITE_NOTADB
])

/** The readable message for the storage failure that failed an effect, if that is what failed it. */


/** The readable message for a SqlError the driver reported as a storage failure. */


// A failed transaction boundary is a SqlError; a failed query is a query error holding the Cause of its SqlError.
function sqlErrors(cause: Cause.Cause<unknown>): SqlError[] {
  return cause.reasons.flatMap((reason) => {
    if (Cause.isInterruptReason(reason)) return []
    const error = Cause.isFailReason(reason) ? reason.error : reason.defect
    if (isSqlError(error)) return [error]
    if (error instanceof EffectDrizzleQueryError && Cause.isCause(error.cause)) return sqlErrors(error.cause)
    return []
  })
}"#;
