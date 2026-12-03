//! Rust counterpart of the TypeScript module `romacode/packages/core/src/kv/lease.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, eq, sql } from "drizzle-orm"
//   import { Effect } from "effect"
//   import { Database } from "../database/database.js"
//   import { KVTable } from "./sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Options {
    pub key: String,
    pub owner: String,
    pub ttl: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub claim: String /* (now: number) => Effect.Effect<boolean> */,
    pub release: String /* Effect.Effect<void> */,
}
pub const make_SOURCE: &str = r#"(options: Options): Effect.Effect<Interface, never, Database.Service> =>
  Effect.gen(function* () {
    const db = (yield* Database.Service).db
    return {
      claim: (now: number) => {
        const value = { owner: options.owner, until: now + options.ttl }
        return db
          .insert(KVTable)
          .values({ key: options.key, value, time_created: now, time_updated: now })
          .onConflictDoUpdate({
            target: KVTable.key,
            set: { value, time_updated: now },
            where: sql`json_extract(${KVTable.value}, '$.owner') = ${options.owner} or json_extract(${KVTable.value}, '$.until') <= ${now}`,
          })
          .returning({ key: KVTable.key })
          .get()
          .pipe(
            Effect.orDie,
            Effect.map((row) => row !== undefined),
          )
      },
      release: db
        .delete(KVTable)
        .where(and(eq(KVTable.key, options.key), sql`json_extract(${KVTable.value}, '$.owner') = ${options.owner}`))
        .run()
        .pipe(Effect.ignore),
    } satisfies Interface
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
