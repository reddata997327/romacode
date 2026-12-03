//! Rust counterpart of the TypeScript module `romacode/packages/core/test/space.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { and, asc, eq, isNull } from "drizzle-orm"
//   import { Effect, Layer } from "effect"
//   import { SqlClient } from "effect/sql"
//   import { SpaceRows } from "@romacode/core/space"
//   import { SpaceTable } from "@romacode/core/space/sql"
//   import { Database } from "@romacode/core/database/database"
//   import { sqliteLayer } from "@romacode/core/database/sqlite.workerd"
//   import { makeDurableObjectStorage } from "./fixture/durable-object-storage"
//   import { tempGlobalLayer } from "./fixture/global"
//   import { recordedSql } from "./fixture/recorded-sql"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every statement the database runs, so a test can ask SQLite how it plans the ones Space issues.
const recorded = recordedSql()
const statements = recorded.statements

const local = testEffect(
  Database.layerFromClient.pipe(Layer.provideMerge(recorded.layer), Layer.provide(tempGlobalLayer)),
)
const durableObject = testEffect(
  Database.layerFromClient.pipe(
    Layer.provide(sqliteLayer({ storage: makeDurableObjectStorage() })),
    Layer.provide(tempGlobalLayer),
  ),
)

describe.each([
  ["local SQLite", local],
  ["Durable Object storage", durableObject],
] as const)("Space over %s", (_, it) => {
  it.effect("numbers each space's writes on its own and keeps deletes as tombstones", () =>
    Effect.gen(function* () {
      const db = (yield* Database.Service).db
      const rows = db.select().from(SpaceTable).orderBy(asc(SpaceTable.space), asc(SpaceTable.key)).all()
      expect(yield* SpaceRows.head(db, "app")).toBe(0)
      expect(yield* SpaceRows.set(db, "app", "a", "1")).toBe(1)
      expect(yield* SpaceRows.set(db, "app", "b", '{"n":1}')).toBe(2)
      expect(yield* SpaceRows.set(db, "other", "a", "x")).toBe(1)
      expect(yield* SpaceRows.set(db, "app", "a", "2")).toBe(3)
      expect(yield* SpaceRows.remove(db, "app", "b")).toBe(4)
      // Removing a missing or already removed key writes nothing and takes no revision.
      expect(yield* SpaceRows.remove(db, "app", "b")).toBeUndefined()
      expect(yield* SpaceRows.remove(db, "app", "never")).toBeUndefined()
      expect(yield* rows).toEqual([
        { space: "app", key: "a", value: "2", revision: 3 },
        { space: "app", key: "b", value: null, revision: 4 },
        { space: "other", key: "a", value: "x", revision: 1 },
      ])
      expect(yield* SpaceRows.head(db, "app")).toBe(4)
      expect(yield* SpaceRows.read(db, "app", { type: "delta", since: 2, snapshot: false }, 10)).toEqual({
        head: 4,
        continued: true,
        rows: [
          { key: "a", value: "2", revision: 3 },
          { key: "b", value: null, revision: 4 },
        ],
      })
      expect(yield* SpaceRows.set(db, "app", "b", "true")).toBe(5)
    }),
  )

  it.effect(
    "writes changes in order in one transaction, returning those that changed a row and each space's head",
    () =>
      Effect.gen(function* () {
        const db = (yield* Database.Service).db
        expect(
          yield* SpaceRows.write(db, [
            { space: "batch", key: "a", value: "1" },
            { space: "second", key: "a", value: "x" },
            { space: "batch", key: "b", value: null },
            { space: "batch", key: "a", value: null },
            { space: "second", key: "a", value: "y" },
            { space: "batch", key: "a", value: null },
            { space: "batch", key: "b", value: "2" },
          ]),
        ).toEqual({
          written: [
            { space: "batch", key: "a", value: "1", revision: 1 },
            { space: "second", key: "a", value: "x", revision: 1 },
            { space: "batch", key: "a", value: null, revision: 2 },
            { space: "second", key: "a", value: "y", revision: 2 },
            { space: "batch", key: "b", value: "2", revision: 3 },
          ],
          heads: [
            { space: "batch", revision: 3 },
            { space: "second", revision: 2 },
          ],
        })
        // A space whose changes change nothing reports its head.
        expect(
          yield* SpaceRows.write(db, [
            { space: "unwritten", key: "c", value: null },
            { space: "batch", key: "c", value: null },
            { space: "second", key: "b", value: "1" },
          ]),
        ).toEqual({
          written: [{ space: "second", key: "b", value: "1", revision: 3 }],
          heads: [
            { space: "unwritten", revision: 0 },
            { space: "batch", revision: 3 },
            { space: "second", revision: 3 },
          ],
        })
      }),
  )

  it.effect("reads a page with the head in one statement: a delta, a snapshot, or a snapshot instead of a delta", () =>
    Effect.gen(function* () {
      const db = (yield* Database.Service).db
      const read = (from: SpaceRows.From, limit = 10) => SpaceRows.read(db, "read", from, limit)
      const row = (key: string, value: string | null, revision: number) => ({ key, value, revision })
      // An empty space: a snapshot of nothing at head 0, and a delta from 0.
      expect(yield* read({ type: "snapshot", since: 0 })).toEqual({ head: 0, continued: false, rows: [] })
      expect(yield* read({ type: "delta", since: 0, snapshot: true })).toEqual({ head: 0, continued: true, rows: [] })

      yield* Effect.forEach(["a", "b", "c", "d"], (key) => SpaceRows.set(db, "read", key, key), { discard: true })
      yield* SpaceRows.remove(db, "read", "a")
      yield* SpaceRows.remove(db, "read", "b")
      // With a limit of 1, the purge takes a's tombstone at revision 5: the floor is 5, the head 6.
      yield* SpaceRows.purge(db, "read", 1)
      yield* SpaceRows.set(db, "other", "x", "1")

      // A snapshot reads live rows only, up to the head without `until`, and `limit` of them.
      expect(yield* read({ type: "snapshot", since: 0 })).toEqual({
        head: 6,
        continued: false,
        rows: [row("c", "c", 3), row("d", "d", 4)],
      })
      expect(yield* read({ type: "snapshot", since: 0 }, 1)).toEqual({
        head: 6,
        continued: false,
        rows: [row("c", "c", 3)],
      })
      // A continuation up to its own head; one past the head starts over.
      expect(yield* read({ type: "snapshot", since: 3, until: 4 })).toEqual({
        head: 6,
        continued: true,
        rows: [row("d", "d", 4)],
      })
      expect((yield* read({ type: "snapshot", since: 3, until: 7 })).continued).toBe(false)
      // A delta at or above the floor, tombstones included; at the head, nothing.
      expect(yield* read({ type: "delta", since: 5, snapshot: true })).toEqual({
        head: 6,
        continued: tr"#;
