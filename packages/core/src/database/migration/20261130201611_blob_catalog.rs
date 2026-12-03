//! Rust counterpart of the TypeScript module `romacode/packages/core/src/database/migration/20261130201611_blob_catalog.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { open, readdir, stat } from "node:fs/promises"
//   import path from "node:path"
//   import { sql } from "drizzle-orm"
//   import { Effect, Schema } from "effect"
//   import { Media } from "@romacode/ai/effect"
//   import { BlobStore } from "@romacode/schema/blob-store"
//   import { Global } from "@romacode/util/global"
//   import type { DatabaseMigration } from "../migration.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn adoptLegacyBlobs(_tx: String /* Parameters<DatabaseMigration.Imperative["up"]>[0] */, _directory: String) {
    // return Effect.gen(function* () {
    //     const names = yield* Effect.promise(() => readdir(directory).catch(() => [] as string[]))
    //     yield* Effect.forEach(names.filter(isID), (id) =>
    //       Effect.acquireUseRelease(
    //         Effect.promise(() => open(path.join(directory, id))),
    //         (handle) =>
    //           Effect.gen(funct
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const isID = Schema.is(BlobStore.ID)

const migration: DatabaseMigration.Imperative = {
  id: "20261130201611_blob_catalog",
  up(tx) {
    return Effect.gen(function* () {
      yield* tx.run(`
        CREATE TABLE \`blob_v2\` (
          \`id\` text PRIMARY KEY,
          \`session_id\` text,
          \`mime\` text NOT NULL,
          \`bytes\` integer NOT NULL,
          \`name\` text,
          \`width\` integer,
          \`height\` integer,
          \`duration_ms\` integer,
          \`metadata\` text,
          \`time_created\` integer NOT NULL,
          \`time_updated\` integer NOT NULL
        );
      `)
      yield* tx.run(
        `CREATE INDEX \`blob_v2_session_idx\` ON \`blob_v2\` (\`session_id\`,\`time_created\`) WHERE "blob_v2"."session_id" is not null;`,
      )
      yield* adoptLegacyBlobs(tx, path.join((yield* Global.Service).data, "blobs"))
    })
  },
}

export default migration

/**
 * The store before `blob_v2` kept each blob as a file named by its ID, with no row. Gives each one a row, so videos
 * generated before the upgrade stay readable; their type is read from the file as on a new write.
 */
on* () {
            const info = yield* Effect.promise(() => stat(path.join(directory, id)))
            const read = (offset: number, length: number) =>
              Effect.promise(async () => {
                const buffer = Buffer.alloc(length)
                return buffer.subarray(0, (await handle.read(buffer, 0, length, offset)).bytesRead)
              })
            const size = Number(info.size)
            const mime = Media.detectMediaType(yield* read(0, 64)) ?? "application/octet-stream"
            const time = Math.round(info.mtimeMs)
            yield* tx.run(
              sql`INSERT OR IGNORE INTO blob_v2 (id, mime, bytes, time_created, time_updated)
                VALUES (${id}, ${mime}, ${size}, ${time}, ${time})`,
            )
          }),
        (handle) => Effect.promise(() => handle.close()),
      ).pipe(
        // A file that can't be read is left as it is rather than holding up the upgrade.
        Effect.catchCause((cause) => Effect.logWarning("skipped an old blob file that could not be read", { id, cause })),
      ),
    )
  })
}"#;
