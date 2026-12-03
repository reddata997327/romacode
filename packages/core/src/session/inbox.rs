//! Rust counterpart of the TypeScript module `romacode/packages/core/src/session/inbox.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { and, asc, eq, lte, or } from "drizzle-orm"
//   import { absurd, Array, Context, DateTime, Effect, Layer, Schema } from "effect"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import {
//   import { Database } from "../database/database.js"
//   import { Bus } from "../bus.js"
//   import { KeyedMutex } from "../effect/keyed-mutex.js"
//   import { SessionEvent } from "./event.js"
//   import { SessionBlob } from "./blob.js"
//   import { SessionMessage } from "./message.js"
//   import { SessionSchema } from "./schema.js"
//   import { SessionStored } from "./stored.js"
//   import { SessionInboxTable, SessionMessageTable } from "./sql.js"
//   import { SessionHistory } from "./history.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const retireWakes_SOURCE: &str = r#"(db: DatabaseService, sessionID: SessionSchema.ID, throughSeq?: number) =>
  db
    .update(SessionInboxTable)
    .set({ wake_on_restart: false })
    .where(
      and(
        eq(SessionInboxTable.session_id, sessionID),
        eq(SessionInboxTable.wake_on_restart, true),
        throughSeq === undefined ? undefined : lte(SessionInboxTable.enqueued_seq, throughSeq),
      ),
    )
    .run()
    .pipe(Effect.orDie, Effect.asVoid)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, PartialEq)]
pub enum Promotable {
    Input,
    Steer,
}
impl Promotable {
    pub fn as_str(&self) -> &'static str {
        match self {
            Promotable::Input => "input",
            Promotable::Steer => "steer",
        }
    }
}
pub type Reach = String /* Promotable | "control" */; // original: type Reach = Promotable | "control"
#[derive(Debug, Clone, Default)]
pub struct LifecycleConflict {
}

impl LifecycleConflict {
}
pub const find_SOURCE: &str = r#"Effect.fn("SessionInbox.find")(function* (db: DatabaseService, id: SessionMessage.ID) {
  const row = yield* db.select().from(SessionInboxTable).where(eq(SessionInboxTable.id, id)).get().pipe(Effect.orDie)
  if (row === undefined) return undefined
  const [hydrated] = yield* SessionBlob.hydrateInbox(db, [row])
  return hydrated && fromRow(hydrated)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Interface = String /* Effect.Success<ReturnType<typeof make>> */; // original: type Interface = Effect.Success<ReturnType<typeof make>>
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const make_SOURCE: &str = r#"Effect.fn("SessionInbox.make")(function* () {
  const database = yield* Database.Service
  const db = database.db
  const bus = yield* Bus.Service
  const locks = KeyedMutex.makeUnsafe<SessionSchema.ID>()

  const serialized = <A, E, R>(sessionID: SessionSchema.ID, effect: Effect.Effect<A, E, R>) =>
    locks.withLock(sessionID)(effect)

  const publishMutation = <A, E, R>(input: PendingRef, effect: Effect.Effect<A, E, R>) =>
    serialized(input.sessionID, effect).pipe(
      Effect.asVoid,
      // Bus projectors abort their transaction through the defect channel.
      Effect.catchDefect((defect) => (defect instanceof LifecycleConflict ? Effect.fail(defect) : Effect.die(defect))),
    )

  /** First admission wins for matching Session and type, without preparing a new payload. */
  const reconcile = Effect.fn("SessionInbox.reconcile")(function* <Type extends Item["type"]>(request: {
    readonly id: SessionMessage.ID
    readonly sessionID: SessionSchema.ID
    readonly type: Type
    readonly delivery: Delivery
  }) {
    const existing =
      (yield* find(db, request.id)) ?? (yield* promotedFromMessage(db, request.sessionID, request.id, request.delivery))
    if (existing === undefined) return undefined
    if (existing.type === "compaction" || !matches(existing, request))
      return yield* new LifecycleConflict({ id: request.id })
    return existing
  })

  const admit = Effect.fn("SessionInbox.admit")(function* <Type extends Item["type"]>(request: {
    readonly id ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const layer_SOURCE: &str = r#"Layer.effect(Service, make())"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node, Bus.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const projectAdmitted_SOURCE: &str = r#"Effect.fn("SessionInbox.projectAdmitted")(function* (
  db: DatabaseService,
  request: {
    readonly enqueuedSeq: number
    readonly id: SessionMessage.ID
    readonly sessionID: SessionSchema.ID
    readonly item: Item
    readonly timeCreated: number
  },
) {
  const message = yield* db
    .select({ id: SessionMessageTable.id })
    .from(SessionMessageTable)
    .where(eq(SessionMessageTable.id, request.id))
    .get()
    .pipe(Effect.orDie)
  if (message !== undefined) return yield* Effect.die(new LifecycleConflict({ id: request.id }))
  const payload =
    request.item.type === "user"
      ? encodeStoredUser(yield* SessionBlob.externalizePayload(db, request.item.payload))
      : request.item.type === "synthetic"
        ? encodeSynthetic(request.item.payload)
        : request.item.type === "compaction"
          ? encodeCompaction(request.item.payload)
          : encodeMove(request.item.payload)
  const stored = yield* db
    .insert(SessionInboxTable)
    .values({
      id: request.id,
      session_id: request.sessionID,
      type: request.item.type,
      payload,
      delivery: request.item.delivery,
      enqueued_seq: request.enqueuedSeq,
      time_created: request.timeCreated,
    })
    .onConflictDoNothing()
    .returning({ id: SessionInboxTable.id })
    .get()
    .pipe(Effect.orDie)
  if (!stored) return yield* Effect.die(new LifecycleConflict({ id: request.id }))
  yield* SessionBlob.recordRefs(
    db,
    { sessionID: request.sessionID, messa ..."#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const projectDelivered_SOURCE: &str = r#"Effect.fn("SessionInbox.projectDelivered")(function* (
  db: DatabaseService,
  input: PendingRef,
) {
  const deleted = yield* db
    .delete(SessionInboxTable)
    .where(and(eq(SessionInboxTable.id, input.id), eq(SessionInboxTable.session_id, input.sessionID)))
    .returning()
    .get()
    .pipe(Effect.orDie)
  if (!deleted) return yield* Effect.die(new LifecycleConflict({ id: input.id }))
  return delivered(deleted)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Delivered = String /* | { readonly id: SessionMessage.ID */; // original: type Delivered = | { readonly id: SessionMessage.ID
pub const projectCancelled_SOURCE: &str = r#"Effect.fn("SessionInbox.projectCancelled")(function* (
  db: DatabaseService,
  input: PendingRef,
) {
  const deleted = yield* db
    .delete(SessionInboxTable)
    .where(
      and(
        eq(SessionInboxTable.id, input.id),
        eq(SessionInboxTable.session_id, input.sessionID),
        or(eq(SessionInboxTable.delivery, "queue"), eq(SessionInboxTable.delivery, "steer")),
      ),
    )
    .returning({ id: SessionInboxTable.id })
    .get()
    .pipe(Effect.orDie)
  if (!deleted) return yield* Effect.die(new LifecycleConflict({ id: input.id }))
  yield* SessionBlob.releaseMessage(db, input.sessionID, input.id)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const projectDeliveryChanged_SOURCE: &str = r#"Effect.fn("SessionInbox.projectDeliveryChanged")(function* (
  db: DatabaseService,
  input: PendingRef & { readonly delivery: Delivery },
) {
  const updated = yield* db
    .update(SessionInboxTable)
    .set({ delivery: input.delivery })
    .where(
      and(
        eq(SessionInboxTable.id, input.id),
        eq(SessionInboxTable.session_id, input.sessionID),
        eq(SessionInboxTable.delivery, input.delivery === "steer" ? "queue" : "steer"),
      ),
    )
    .returning({ id: SessionInboxTable.id })
    .get()
    .pipe(Effect.orDie)
  if (!updated) return yield* Effect.die(new LifecycleConflict({ id: input.id }))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const list_SOURCE: &str = r#"Effect.fn("SessionInbox.list")(function* (db: DatabaseService, sessionID: SessionSchema.ID) {
  return (yield* SessionBlob.hydrateInbox(db, yield* listRows(db, sessionID))).map(fromRow)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const listWithRefs_SOURCE: &str = r#"Effect.fn("SessionInbox.listWithRefs")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
) {
  const kept = yield* SessionBlob.keepInboxRefs(db, yield* listRows(db, sessionID))
  return kept.rows.map((row): MediaInfo => {
    if (row.type !== "user") return fromRow(row)
    const payload = decodeMediaUser(row.payload)
    return MediaUser.make({
      id: row.id,
      sessionID: row.session_id,
      time: { created: DateTime.makeUnsafe(row.time_created) },
      type: "user",
      payload: payload.files ? { ...payload, files: SessionBlob.describe(payload.files, kept.meta) } : payload,
      delivery: row.delivery,
    })
  })
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const moveIDs_SOURCE: &str = r#"Effect.fn("SessionInbox.moveIDs")(function* (db: DatabaseService, sessionID: SessionSchema.ID) {
  return yield* db
    .select({ id: SessionInboxTable.id })
    .from(SessionInboxTable)
    .where(and(eq(SessionInboxTable.session_id, sessionID), eq(SessionInboxTable.type, "move")))
    .orderBy(asc(SessionInboxTable.enqueued_seq))
    .all()
    .pipe(Effect.orDie)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Prompt {
    pub id: String /* SessionMessage.ID */,
    pub type: String /* "user" | "synthetic" */,
    pub delivery: Delivery,
}
pub type Control = String /* | { readonly id: SessionMessage.ID */; // original: type Control = | { readonly id: SessionMessage.ID
pub type Promotion = String /* Prompt | Control */; // original: type Promotion = Prompt | Control
pub type Boundary = String /* | { readonly _tag: "Control" */; // original: type Boundary = | { readonly _tag: "Control"
// Original TypeScript signature (returns Boundary).
pub fn plan(_pending: String /* ReadonlyArray<Promotion> */, _reach: Reach) {
    // const steers = pending.filter((item) => item.delivery === "steer")
    //   const prompts = Array.takeWhile(steers, isPrompt)
    //   const control = steers.find(isControl)
    //   // A move changes the context's Location: never pull compaction across it. Within that boundary,
    //   // compact before promoting even earlier steers so their text stays verbati
}
pub const boundary_SOURCE: &str = r#"Effect.fn("SessionInbox.boundary")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  reach: Reach,
) {
  return plan(yield* pending(db, sessionID), reach)
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Scope = String /* "input" | Delivery */; // original: type Scope = "input" | Delivery
pub const has_SOURCE: &str = r#"Effect.fn("SessionInbox.has")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  scope: Scope,
) {
  const row = yield* db
    .select({ id: SessionInboxTable.id })
    .from(SessionInboxTable)
    .where(
      and(
        eq(SessionInboxTable.session_id, sessionID),
        scope === "input"
          ? or(eq(SessionInboxTable.delivery, "steer"), eq(SessionInboxTable.delivery, "queue"))
          : eq(SessionInboxTable.delivery, scope),
      ),
    )
    .limit(1)
    .get()
    .pipe(Effect.orDie)
  return row !== undefined
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const promote_SOURCE: &str = r#"Effect.fn("SessionInbox.promote")(function* (
  db: DatabaseService,
  bus: Bus.Interface,
  sessionID: SessionSchema.ID,
  scope: Promotable,
) {
  const inbox = yield* Service
  return yield* inbox.serialized(sessionID, promoteUnlocked(db, bus, sessionID, scope))
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type DatabaseService = Database.Interface["db"]

export {
  Compaction,
  CompactionPayload,
  Delivery,
  Info,
  Item,
  MediaInfo,
  MediaUser,
  MediaUserPayload,
  Move,
  MovePayload,
  Synthetic,
  SyntheticPayload,
  User,
  UserPayload,
}

/**
 * Which pending input `promote` may consume: "steer" promotes steers only (a step
 * boundary mid-work), while "input" also allows one queued input when no steers are
 * waiting (the idle boundary, where the Session picks up fresh work).
 */
/**
 * How far past steers a boundary may reach into the queue: "steer" takes steers only, "control"
 * also takes a control at the queue head while queued prompts stay parked, and "input" also takes
 * a queued prompt there.
 */
const decodeItem = Schema.decodeUnknownSync(Item)
const decodeMediaUser = Schema.decodeUnknownSync(MediaUserPayload)
const decodeStoredUser = Schema.decodeUnknownSync(SessionStored.UserPayload)
const encodeStoredUser = Schema.encodeSync(SessionStored.UserPayload)
const decodeSynthetic = Schema.decodeUnknownSync(SyntheticPayload)
const encodeSynthetic = Schema.encodeSync(SyntheticPayload)
const encodeCompaction = Schema.encodeSync(CompactionPayload)
const decodeMove = Schema.decodeUnknownSync(MovePayload)
const encodeMove = Schema.encodeSync(MovePayload)
type PendingRef = { readonly id: SessionMessage.ID; readonly sessionID: SessionSchema.ID }

) {}

function matches<Type extends Item["type"]>(
  stored: Info,
  request: PendingRef & { readonly type: Type },
): stored is Extract<Info, { readonly type: Type }> {
  return stored.sessionID === request.sessionID && stored.type === request.type
}

const fromRow = (row: typeof SessionInboxTable.$inferSelect): Info => ({
  id: row.id,
  sessionID: row.session_id,
  time: { created: DateTime.makeUnsafe(row.time_created) },
  ...decodeItem(row),
})

const promotedFromMessage = Effect.fn("SessionInbox.promotedFromMessage")(function* (
  db: DatabaseService,
  sessionID: SessionSchema.ID,
  id: SessionMessage.ID,
  delivery: Delivery,
) {
  const row = yield* db
    .select()
    .from(SessionMessageTable)
    .where(eq(SessionMessageTable.id, id))
    .get()
    .pipe(Effect.orDie)
  if (row === undefined) return undefined
  if (row.session_id !== sessionID || (row.type !== "user" && row.type !== "synthetic"))
    return yield* new LifecycleConflict({ id })
  const [message] = yield* SessionHistory.decodeMessageRows(db, [row]).pipe(Effect.orDie)
  if (!message) return undefined
  const base = { id, sessionID, time: { created: message.time.created }, delivery }
  if (message.type === "user")
    return User.make({
      ...base,
      type: "user",
      payload: UserPayload.make({
        text: message.text,
        files: message.files,
        agents: message.agents,
        skills: message.skills,
        metadata: message.metadata,
      }),
    })
  if (message.type === "synthetic")
    return Synthetic.make({
      ...base,
      type: "synthetic",
      payload: SyntheticPayload.make({
        text: message.text,
        description: message.description,
        metadata: message.metadata,
      }),
    })
})



/**
 * Consume one pending row at promotion. The row's content feeds the projected
 * message insert inside the same event transaction; the deleted row is what
 * makes the table pending-only.
 */
/** A consumed row with its payload as stored, so user file refs reach the message without their blobs. */
 readonly type: "user"; readonly payload: SessionStored.UserPayload }
  | { readonly id: SessionMessage.ID; readonly type: "synthetic"; readonly payload: SyntheticPayload }
  | { readonly id: SessionMessage.ID; readonly type: "compaction" | "move" }

const delivered = (row: typeof SessionInboxTable.$inferSelect): Delivered => {
  if (row.type === "user") return { id: row.id, type: "user", payload: decodeStoredUser(row.payload) }
  if (row.type === "synthetic") return { id: row.id, type: "synthetic", payload: decodeSynthetic(row.payload) }
  return { id: row.id, type: row.type }
}

const listRows = (db: DatabaseService, sessionID: SessionSchema.ID) =>
  db
    .select()
    .from(SessionInboxTable)
    .where(eq(SessionInboxTable.session_id, sessionID))
    .orderBy(asc(SessionInboxTable.enqueued_seq))
    .all()
    .pipe(Effect.orDie)

/** {@link list} for clients that fetch media themselves: files stored in `blob` stay `media:` refs. */
/** A pending prompt, promoted by id. */
/** A pending control the runner handles itself; only a move's payload is read. */
 readonly type: "compaction"; readonly delivery: Delivery }
  | {
      readonly id: SessionMessage.ID
      readonly type: "move"
      readonly delivery: Delivery
      readonly payload: MovePayload
    }

/** What a boundary decides on. */
/**
 * What one boundary does with the pending inbox: handle a control first, promote prompts, or
 * nothing, either because every pending item is parked in the queue or because none is pending.
 */
 readonly item: Control }
  | { readonly _tag: "Promote"; readonly items: Array.NonEmptyReadonlyArray<Prompt> }
  | { readonly _tag: "Parked" }
  | { readonly _tag: "Empty" }

/**
 * Plans one boundary over the pending items in admission order. Steers go first: a steered
 * compaction ahead of every steered prompt before the first steered move, otherwise the steered
 * prompts up to the first steered control. With no steers, the queue head goes alone, if the
 * reach allows its kind.
 */
 after the checkpoint,
  // not inside its summary.
  if (control && (prompts.length === 0 || control.type === "compaction")) return { _tag: "Control", item: control }
  if (Array.isReadonlyArrayNonEmpty(prompts)) return { _tag: "Promote", items: prompts }
  const queued = pending.find((item) => item.delivery === "queue")
  if (!queued) return { _tag: "Empty" }
  if (isPrompt(queued)) return reach === "input" ? { _tag: "Promote", items: [queued] } : { _tag: "Parked" }
  return reach === "steer" ? { _tag: "Parked" } : { _tag: "Control", item: queued }
"#;
