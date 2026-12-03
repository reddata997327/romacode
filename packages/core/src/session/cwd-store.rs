//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/cwd-store.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { eq } from "drizzle-orm"
//   import { Effect, Option, Schema } from "effect"
//   import type { Database } from "../database/database.js"
//   import { Environment } from "../environment/index.js"
//   import type { SessionSchema } from "./schema.js"
//   import { SessionTable } from "./sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ).
pub fn readStored(_metadata: String /* SessionSchema.Metadata | null */) {
    // readonly cwd: Environment.Place | undefined
    //   readonly metadata: SessionSchema.Metadata | undefined
}
// Original TypeScript signature (returns SessionSchema.Metadata | null).
pub fn writeStored(_metadata: String /* SessionSchema.Metadata | null */, _cwd: String /* Environment.Place */) {
    // if (!cwd && (!metadata || !Object.hasOwn(metadata, metadataKey))) return metadata ?? null
    //   const clean = Object.fromEntries(Object.entries(metadata ?? {}).filter(([key]) => key !== metadataKey))
    //   const next = cwd ? { ...clean, [metadataKey]: cwd } : clean
    //   return Object.keys(next).length > 0 ? next : null
}
pub const read_SOURCE: &str = r#"Effect.fn("SessionCwd.read")(function* (db: Database.Interface["db"], sessionID: SessionSchema.ID) {
  const row = yield* db
    .select({ metadata: SessionTable.metadata })
    .from(SessionTable)
    .where(eq(SessionTable.id, sessionID))
    .get()
    .pipe(Effect.orDie)
  return readStored(row?.metadata).cwd
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const write_SOURCE: &str = r#"Effect.fn("SessionCwd.write")(function* (
  db: Database.Interface["db"],
  sessionID: SessionSchema.ID,
  cwd: Environment.Place | undefined,
) {
  const row = yield* db
    .select({ metadata: SessionTable.metadata })
    .from(SessionTable)
    .where(eq(SessionTable.id, sessionID))
    .get()
    .pipe(Effect.orDie)
  if (!row) return
  const existing = readStored(row.metadata)
  if (existing.cwd?.absolute === cwd?.absolute && existing.cwd?.environment.id === cwd?.environment.id) return
  yield* db
    .update(SessionTable)
    .set({ metadata: writeStored(row.metadata, cwd) })
    .where(eq(SessionTable.id, sessionID))
    .run()
    .pipe(Effect.orDie)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Experimental storage inside session_v2.metadata so this stays internal with zero DB migration.
// Stripped from public Session.Info.metadata and preserved across MetadataUpdated.
const metadataKey = "$romacode_experimental_cwd"
const decodePlace = Schema.decodeUnknownOption(Environment.Place)

 {
  if (!metadata) return { cwd: undefined, metadata: undefined }
  if (!Object.hasOwn(metadata, metadataKey)) return { cwd: undefined, metadata }
  const cwd = Option.getOrUndefined(decodePlace(metadata[metadataKey]))
  const rest = Object.fromEntries(Object.entries(metadata).filter(([key]) => key !== metadataKey))
  return { cwd, metadata: Object.keys(rest).length > 0 ? rest : undefined }
}"#;
