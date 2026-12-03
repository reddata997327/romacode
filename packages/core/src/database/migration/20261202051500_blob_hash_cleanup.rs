//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261202051500_blob_hash_cleanup.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { unlink } from "node:fs/promises"
//   import path from "node:path"
//   import { sql } from "drizzle-orm"
//   import { Effect } from "effect"
//   import { Global } from "@romacode/util/global"
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Removes the files `20261202041631_blob_hash` linked to their hash, once that has committed. Safe to rerun. */
const migration: DatabaseMigration.Imperative = {
  id: "20261202051500_blob_hash_cleanup",
  up(tx) {
    return Effect.gen(function* () {
      const directory = path.join((yield* Global.Service).data, "blobs")
      const rows = yield* tx.all<{ id: string }>(sql`SELECT id FROM blob_v2`)
      yield* Effect.forEach(
        rows,
        (row) =>
          Effect.promise(() =>
            unlink(path.join(directory, row.id)).catch((error: NodeJS.ErrnoException) => {
              if (error.code !== "ENOENT") throw error
            }),
          ),
        { discard: true },
      )
    })
  },
}

export default migration"#;
