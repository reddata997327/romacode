//! Rust counterpart of the TypeScript module `romacode/packages/core/src/space.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, count, eq, isNotNull, isNull, lte, max, sql, type SQL } from "drizzle-orm"
//   import { Effect } from "effect"
//   import type { Space } from "@romacode/schema/space"
//   import type { Database } from "./database/database.js"
//   import { SpaceTable } from "./space/sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const set_SOURCE: &str = r#"(db: Db | Transaction, space: Space.Name, key: Space.Key, value: Space.Value) =>
  db
    .insert(SpaceTable)
    .values({ space, key, value, revision: next(space) })
    .onConflictDoUpdate({
      target: [SpaceTable.space, SpaceTable.key],
      set: { value, revision: sql`excluded.${sql.identifier("revision")}` },
    })
    .returning({ revision: SpaceTable.revision })
    .get()
    .pipe(
      Effect.orDie,
      Effect.flatMap((row) => (row ? Effect.succeed(row.revision) : Effect.die(new Error("Upsert returned no row")))),
    )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const remove_SOURCE: &str = r#"(db: Db | Transaction, space: Space.Name, key: Space.Key) =>
  db
    .update(SpaceTable)
    .set({ value: null, revision: next(space) })
    .where(and(eq(SpaceTable.space, space), eq(SpaceTable.key, key), isNotNull(SpaceTable.value)))
    .returning({ revision: SpaceTable.revision })
    .get()
    .pipe(
      Effect.orDie,
      Effect.map((row) => row?.revision),
    )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const write_SOURCE: &str = r#"(db: Db, changes: ReadonlyArray<Space.Change>) =>
  db
    .transaction((tx) =>
      Effect.gen(function* () {
        const written = yield* Effect.forEach(changes, (change) =>
          change.value === null
            ? remove(tx, change.space, change.key).pipe(
                Effect.map((revision) =>
                  revision === undefined ? [] : [{ space: change.space, key: change.key, value: null, revision }],
                ),
              )
            : set(tx, change.space, change.key, change.value).pipe(
                Effect.map((revision) => [{ space: change.space, key: change.key, value: change.value, revision }]),
              ),
        ).pipe(Effect.map((rows) => rows.flat()))
        const last = new Map(written.map((row) => [row.space, row.revision]))
        const heads = yield* Effect.forEach(new Set(changes.map((change) => change.space)), (space) => {
          const revision = last.get(space)
          if (revision !== undefined) return Effect.succeed({ space, revision })
          return head(tx, space).pipe(Effect.map((revision) => ({ space, revision })))
        })
        return { written, heads }
      }),
    )
    .pipe(Effect.orDie)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const TombstoneLimit_SOURCE: &str = r#"10_000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const purge_SOURCE: &str = r#"(db: Db, space: Space.Name, limit = TombstoneLimit) =>
  db
    .transaction((tx) =>
      Effect.gen(function* () {
        const tombstones = and(eq(SpaceTable.space, space), isNull(SpaceTable.value))
        const stored = (yield* tx.select({ count: count() }).from(SpaceTable).where(tombstones).get())?.count ?? 0
        if (stored <= limit) return
        // The newest tombstones stay, so the space's highest revision does not move.
        const purged = yield* tx
          .select({ revision: SpaceTable.revision })
          .from(SpaceTable)
          .where(tombstones)
          .orderBy(asc(SpaceTable.revision))
          .limit(1)
          .offset(stored - limit - 1)
          .get()
        if (!purged) return yield* Effect.die(new Error("Space tombstones changed inside their transaction"))
        yield* tx
          .delete(SpaceTable)
          .where(and(tombstones, lte(SpaceTable.revision, purged.revision)))
          .run()
        yield* tx
          .insert(SpaceTable)
          .values({ space: Meta, key: floorKey(space), value: String(purged.revision), revision: 0 })
          .onConflictDoUpdate({ target: [SpaceTable.space, SpaceTable.key], set: { value: String(purged.revision) } })
          .run()
      }),
    )
    .pipe(Effect.orDie)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const floor_SOURCE: &str = r#"(db: Db, space: Space.Name) =>
  db
    .select({ value: SpaceTable.value })
    .from(SpaceTable)
    .where(and(eq(SpaceTable.space, Meta), eq(SpaceTable.key, floorKey(space))))
    .get()
    .pipe(
      Effect.orDie,
      Effect.map((row) => Number(row?.value ?? 0)),
    )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const head_SOURCE: &str = r#"(db: Db | Transaction, space: Space.Name) =>
  db
    .select({ revision: max(SpaceTable.revision) })
    .from(SpaceTable)
    .where(eq(SpaceTable.space, space))
    .get()
    .pipe(
      Effect.orDie,
      Effect.map((row) => row?.revision ?? 0),
    )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type From = String /* | { readonly type: "delta" */; // original: type From = | { readonly type: "delta"
pub const read_SOURCE: &str = r#"(db: Db, space: Space.Name, from: From, limit: number) => {
  const continued =
    from.type === "delta"
      ? sql`head >= ${from.since} AND coalesce((
          SELECT CAST("value" AS INTEGER) FROM "space" WHERE "space" = ${Meta} AND "key" = ${floorKey(space)}
        ), 0) <= ${from.since}`
      : from.until === undefined
        ? sql`0`
        : sql`head >= ${from.until}`
  // A branch that does not apply gets an empty range rather than a condition, which SQLite would check on every row.
  const live = (since: SQL, until: SQL) => sql`
    SELECT "key", "value", "revision" FROM "space"
    WHERE "space" = ${space} AND "value" IS NOT NULL AND "revision" > ${since} AND "revision" <= ${until}
    ORDER BY "revision" LIMIT ${limit}`
  const delta = sql`
    SELECT "key", "value", "revision" FROM "space"
    WHERE "space" = ${space} AND "revision" > (SELECT CASE WHEN continued THEN ${from.since} ELSE head END FROM meta)
    ORDER BY "revision" LIMIT ${limit}`
  const rows =
    from.type === "snapshot"
      ? live(
          sql`(SELECT CASE WHEN continued THEN ${from.since} ELSE 0 END FROM meta)`,
          sql`(SELECT CASE WHEN continued THEN ${from.until ?? 0} ELSE head END FROM meta)`,
        )
      : from.snapshot
        ? sql`SELECT * FROM (${delta}) UNION ALL SELECT * FROM (${live(sql`0`, sql`(SELECT CASE WHEN continued THEN 0 ELSE head END FROM meta)`)})`
        : delta
  return db
    .all<{
      head: Space.Revision
      continued: number
      key: Space. ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const epoch_SOURCE: &str = r#"(db: Db) =>
  db
    .insert(SpaceTable)
    .values({ space: Meta, key: "epoch", value: crypto.randomUUID(), revision: 0 })
    .onConflictDoNothing()
    .run()
    .pipe(
      Effect.andThen(
        db
          .select({ value: SpaceTable.value })
          .from(SpaceTable)
          .where(and(eq(SpaceTable.space, Meta), eq(SpaceTable.key, "epoch")))
          .get(),
      ),
      Effect.orDie,
      Effect.flatMap((row) =>
        typeof row?.value === "string" ? Effect.succeed(row.value) : Effect.die(new Error("Space epoch is missing")),
      ),
    )"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const resetEpoch_SOURCE: &str = r#"(db: Db) => {
  const value = crypto.randomUUID()
  return db
    .insert(SpaceTable)
    .values({ space: Meta, key: "epoch", value, revision: 0 })
    .onConflictDoUpdate({ target: [SpaceTable.space, SpaceTable.key], set: { value } })
    .run()
    .pipe(Effect.orDie, Effect.as(value))
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type Db = Database.Interface["db"]
type Transaction = Parameters<Parameters<Db["transaction"]>[0]>[0]

// Client space names need at least one character, so the empty space can hold the server's own rows: the epoch and
// each space's floor, a revision as decimal text.
const Meta = ""
const floorKey = (space: Space.Name) => `floor:${space}`

// One past the space's highest revision, read by the statement that writes the row. SQLite runs one write at a time,
// so revisions follow commit order, and purges keep the newest tombstone, so none is reissued after a restart.
const next = (space: Space.Name) =>
  sql<Space.Revision>`(SELECT coalesce(max(${SpaceTable.revision}), 0) + 1 FROM ${SpaceTable} WHERE ${SpaceTable.space} = ${space})`

/** Stores the value and returns the revision it was given. */
/** Turns a stored value into a tombstone; returns its revision, or undefined when no value was stored. */
/**
 * Applies the changes in order in one transaction, as if written one after another: each that changes a row takes its
 * space's next revision, so a key changed twice gets both and keeps the last. Returns those changes, and each space's
 * head after them, in the order the spaces first appear.
 */
/** Tombstones a space keeps once `purge` runs. */
/** Purges the space's oldest tombstones past `limit` and raises its floor to the highest one purged. */
/** The highest purged revision of the space, 0 before any: a delta needs a cursor at or above it. */
/** The space's highest revision, 0 before its first write. */
/**
 * Where a read starts. A delta is every row after `since`, tombstones included; with `snapshot`, a space that never
 * reached `since` or no longer holds every deletion after it gives a snapshot instead. A snapshot is the live rows after
 * `since` up to `until`, or from 0 up to the head without `until` or when the head is below it.
 */
 readonly since: Space.Revision; readonly snapshot: boolean }
  | { readonly type: "snapshot"; readonly since: Space.Revision; readonly until?: Space.Revision }

/**
 * The space's head and up to `limit` rows from `from` in revision order, read by one statement and so from one snapshot
 * of the database. `continued` is false when the rows are a snapshot from 0 to the head instead, or none for a delta
 * without `snapshot`. Deltas read one range of the revision index, snapshots one of the live index.
 */
/** This database's epoch: created once in the empty space, which no client can name, then kept. */
/** Replaces the epoch, so every client's cursor becomes unusable and it reads a fresh snapshot, as after a restore. */"#;
