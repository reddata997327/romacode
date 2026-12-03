//! Rust counterpart of the TypeScript module `romacode/packages/core/src/kv.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, eq, gt, gte, lt } from "drizzle-orm"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { Database } from "./database/database.js"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { KVTable } from "./kv/sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Value = String /* Schema.Json */; // original: type Value = Schema.Json
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Entry {
    pub key: String,
    pub value: Value,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanOptions {
    pub prefix: String,
    pub after: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ScanResult {
    pub entries: Vec<String /* readonly Entry */>,
    pub next: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub get: String /* (key: string) => Effect.Effect<Value | undefined> */,
    pub set: String /* (key: string, value: Value) => Effect.Effect<void> */,
    pub remove: String /* (key: string) => Effect.Effect<void> */,
    pub scan: String /* (options: ScanOptions) => Effect.Effect<ScanResult> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const scanAll_SOURCE: &str = r#"Effect.fn("KV.scanAll")(function* (kv: Interface, prefix: string, limit?: number) {
  const entries: Entry[] = []
  let after: string | undefined
  while (true) {
    const page = yield* kv.scan({ prefix, after, limit })
    entries.push(...page.entries)
    if (page.next === undefined) return entries
    after = page.next
  }
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn prefixEnd(_prefix: String) {
    // const points = Array.from(prefix)
    //   const index = points.findLastIndex((value) => value.codePointAt(0)! < 0x10ffff)
    //   if (index < 0) return undefined
    //   return `${points.slice(0, index).join("")}${String.fromCodePoint(points[index].codePointAt(0)! + 1)}`
}
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Every entry under `prefix`, following `scan`'s pages in key order. */
const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const db = (yield* Database.Service).db
    return Service.of({
      get: Effect.fn("KV.get")(function* (key) {
        return (yield* db
          .select({ value: KVTable.value })
          .from(KVTable)
          .where(eq(KVTable.key, key))
          .get()
          .pipe(Effect.orDie))?.value
      }),
      set: Effect.fn("KV.set")(function* (key, value) {
        yield* db
          .insert(KVTable)
          .values({ key, value })
          .onConflictDoUpdate({ target: KVTable.key, set: { value, time_updated: Date.now() } })
          .run()
          .pipe(Effect.orDie)
      }),
      remove: Effect.fn("KV.remove")(function* (key) {
        yield* db.delete(KVTable).where(eq(KVTable.key, key)).run().pipe(Effect.orDie)
      }),
      scan: Effect.fn("KV.scan")(function* (options) {
        const limit = Number.isNaN(options.limit) ? 100 : Math.min(Math.max(Math.floor(options.limit ?? 100), 1), 1000)
        const end = prefixEnd(options.prefix)
        const rows = yield* db
          .select({ key: KVTable.key, value: KVTable.value })
          .from(KVTable)
          .where(
            and(
              options.prefix === "" ? undefined : gte(KVTable.key, options.prefix),
              end === undefined ? undefined : lt(KVTable.key, end),
              options.after === undefined ? undefined : gt(KVTable.key, options.after),
            ),
          )
          .orderBy(asc(KVTable.key))
          .limit(limit + 1)
          .all()
          .pipe(Effect.orDie)
        const entries = rows.slice(0, limit)
        if (rows.length <= limit) return { entries }
        return { entries, next: entries[entries.length - 1].key }
      }),
    })
  }),
)"#;
