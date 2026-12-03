//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/instruction-entry.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, eq, isNotNull, isNull, ne, or } from "drizzle-orm"
//   import { Context, Effect, Layer, Schema } from "effect"
//   import { InstructionEntry } from "@romacode/schema/instruction-entry"
//   import { Database } from "../database/database.js"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Instructions } from "../instructions/index.js"
//   import { SessionSchema } from "./schema.js"
//   import { InstructionEntryTable } from "./sql.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Key_SOURCE: &str = r#"InstructionEntry.Key"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Key = String /* typeof Key.Type */; // original: type Key = typeof Key.Type
pub const Info_SOURCE: &str = r#"InstructionEntry.Info"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* typeof Info.Type */; // original: type Info = typeof Info.Type
pub const Snapshot_SOURCE: &str = r#"InstructionEntry.Snapshot"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Snapshot = String /* typeof Snapshot.Type */; // original: type Snapshot = typeof Snapshot.Type
pub const MaxValueBytes_SOURCE: &str = r#"InstructionEntry.MaxValueBytes"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ValueTooLargeError_SOURCE: &str = r#"InstructionEntry.ValueTooLargeError"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const snapshot_SOURCE: &str = r#"Effect.fn("InstructionEntry.snapshot")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
) {
  return yield* rows(db, sessionID, true)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const initialize_SOURCE: &str = r#"Effect.fn("InstructionEntry.initialize")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  entries: Snapshot,
  created: number,
) {
  const batches = Array.from({ length: Math.ceil(entries.length / InsertBatchSize) }, (_, index) =>
    entries.slice(index * InsertBatchSize, (index + 1) * InsertBatchSize),
  )
  yield* Effect.forEach(
    batches,
    (batch) =>
      db
        .insert(InstructionEntryTable)
        .values(
          batch.map((entry) => ({
            ...entry,
            session_id: sessionID,
            time_created: created,
            time_updated: created,
          })),
        )
        .run()
        .pipe(Effect.orDie),
    { discard: true },
  )
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub list: String /* (sessionID: SessionSchema.ID) => Effect.Effect<ReadonlyArray<Info>> */,
    pub put: String /* (input: { */,
    pub sessionID: String /* SessionSchema.ID */,
    pub key: Key,
    pub value: String /* Schema.Json */,
    pub load: String /* (sessionID: SessionSchema.ID) => Effect.Effect<Instructions.List> */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DatabaseService = Database.Interface["db"]
const InsertBatchSize = 10

const rows = Effect.fnUntraced(function* (db: DatabaseService, sessionID: SessionSchema.ID, includeRemoved: boolean) {
  return yield* db
    .select({
      key: InstructionEntryTable.key,
      value: InstructionEntryTable.value,
      removed: InstructionEntryTable.removed,
    })
    .from(InstructionEntryTable)
    .where(
      and(
        eq(InstructionEntryTable.session_id, sessionID),
        includeRemoved ? undefined : eq(InstructionEntryTable.removed, false),
      ),
    )
    .orderBy(asc(InstructionEntryTable.key))
    .all()
    .pipe(Effect.orDie)
})





const renderValue = (value: Schema.Json) => (typeof value === "string" ? value : JSON.stringify(value, null, 2))

const renderBlock = (key: Key, value: Schema.Json) =>
  [`<context key="${key}">`, renderValue(value), "</context>"].join("\n")

// Rendering stays mechanism-neutral: the model sees session context, not how
// it was attached. Only chronological updates and removals carry narration.
const source = (entry: Info & { readonly removed: boolean }) =>
  Instructions.make<Schema.Json>({
    key: Instructions.Key.make(`api/${entry.key}`),
    codec: Schema.toCodecJson(Schema.Json),
    read: Effect.succeed(entry.removed ? Instructions.removed : entry.value),
    render: {
      initial: (value) => renderBlock(entry.key, value),
      changed: (_previous, value) =>
        [
          `The context under "${entry.key}" changed and supersedes the previous value:`,
          renderBlock(entry.key, value),
        ].join("\n"),
      removed: () => `The context under "${entry.key}" no longer applies. Disregard it.`,
    },
  })

const layer = Layer.effect(
  Service,
  Effect.gen(function* () {
    const { db } = yield* Database.Service

    const list = Effect.fn("InstructionEntry.list")(function* (sessionID: SessionSchema.ID) {
      return (yield* rows(db, sessionID, false)).map((row) => ({ key: row.key, value: row.value }))
    })

    const put = Effect.fn("InstructionEntry.put")(function* (input: Parameters<Interface["put"]>[0]) {
      const actualBytes = Buffer.byteLength(JSON.stringify(input.value), "utf8")
      if (actualBytes > MaxValueBytes)
        yield* new ValueTooLargeError({
          actualBytes,
          maxBytes: MaxValueBytes,
          message: `Instruction entry value is ${actualBytes} bytes; the limit is ${MaxValueBytes} bytes`,
        })
      const changed =
        input.value === null
          ? isNotNull(InstructionEntryTable.value)
          : or(isNull(InstructionEntryTable.value), ne(InstructionEntryTable.value, input.value))
      yield* db
        .insert(InstructionEntryTable)
        .values({ session_id: input.sessionID, key: input.key, value: input.value, removed: false })
        .onConflictDoUpdate({
          target: [InstructionEntryTable.session_id, InstructionEntryTable.key],
          set: { value: input.value, removed: false, time_updated: Date.now() },
          setWhere: or(eq(InstructionEntryTable.removed, true), changed),
        })
        .run()
        .pipe(Effect.orDie)
    })

    const remove = Effect.fn("InstructionEntry.remove")(function* (input: Parameters<Interface["remove"]>[0]) {
      yield* db
        .update(InstructionEntryTable)
        .set({ value: null, removed: true, time_updated: Date.now() })
        .where(
          and(
            eq(InstructionEntryTable.session_id, input.sessionID),
            eq(InstructionEntryTable.key, input.key),
            eq(InstructionEntryTable.removed, false),
          ),
        )
        .run()
        .pipe(Effect.orDie)
    })

    const load = Effect.fn("InstructionEntry.load")(function* (sessionID: SessionSchema.ID) {
      return Instructions.combine((yield* rows(db, sessionID, true)).map(source))
    })

    return Service.of({ list, put, remove, load })
  }),
)"#;
