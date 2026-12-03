//! Rust counterpart of the TypeScript module `romacode/packages/server/src/space-store.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SpaceRows } from "@romacode/core/space"
//   import { Database } from "@romacode/core/database/database"
//   import { KeyedMutex } from "@romacode/core/effect/keyed-mutex"
//   import { Space } from "@romacode/schema/space"
//   import { Event } from "@romacode/schema/event"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Clock, Context, Effect, Layer, Scope } from "effect"
//   import { EventFeed } from "./event-feed"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const BatchSize: i64 = 500;
pub const PurgeInterval: i64 = 64;
pub type Change = String /* typeof Space.Event.Updated.Type | typeof Space.Event.Deleted.Type */; // original: type Change = typeof Space.Event.Updated.Type | typeof Space.Event.Deleted.Type
pub type Listener = String /* (change: Change) => Effect.Effect<void> */; // original: type Listener = (change: Change) => Effect.Effect<void>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Interface {
    pub write: String /* ( */,
    pub changes: String /* ReadonlyArray<Space.Change>, */,
    pub epoch: String,
    pub resetEpoch: String /* Effect.Effect<void> */,
    pub sync: String /* ( */,
    pub attach: String /* (stream: string, send: Send) => Effect.Effect<void, never, Scope.Scope> */,
    pub subscribe: String /* ( */,
    pub stream: String /* string, */,
    pub unsubscribe: String /* (stream: string, spaces: ReadonlyArray<Space.Name>) => Effect.Effect<boolean> */,
    pub listen: String /* (listener: Listener) => Effect.Effect<Effect.Effect<void>> */,
    pub type: String /* "delta", */,
    pub entries: String /* entries(kept), */,
    pub deleted: String /* deleted(kept), */,
    pub cursor: String /* `${epoch}.${revision}`, */,
    pub next: String /* more ? `${epoch}.${revision}` : undefined, */,
    pub covered: String /* 0, */,
    pub events: String /* [{ id: Event.ID.create(), created, type: Space.Event.Resync.type, data: { space } }], */,
    pub read: String /* read.rows.length, */,
}
#[derive(Debug, Clone, Default)]
pub struct Service {
}

impl Service {
}
pub const node_SOURCE: &str = r#"makeGlobalNode({ service: Service, layer, deps: [Database.node] })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const extension_SOURCE: &str = r#"Effect.gen(function* () {
  const store = yield* Service
  return { open: (stream, send) => store.attach(stream, send) } satisfies EventFeed.Extension
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Rows one sync, or one subscribe's catch-up, reads at most across all its spaces. */
/** Tombstone-creating deletes in a space between two checks of its tombstones against `SpaceRows.TombstoneLimit`. */
type Send = (event: typeof Space.Event.Resync.Type | Change) => Effect.Effect<void>

och")(function* () {
        epoch = yield* SpaceRows.resetEpoch(db)
      })(),
      sync: Effect.fn("SpaceStore.sync")(function* (requests) {
        const pages = new Array<Space.Page>()
        let budget = BatchSize
        for (const request of requests) {
          if (budget === 0) break
          const next = yield* page(request.space, request.cursor, budget)
          budget -= next.entries.length + (next.type === "delta" ? next.deleted.length : 0)
          pages.push(next)
        }
        return pages
      }),
      attach: (id, send) =>
        Effect.acquireRelease(
          Effect.sync(() => streams.set(id, { send, spaces: new Map() })),
          () => Effect.sync(() => streams.delete(id)),
        ).pipe(Effect.asVoid),
      subscribe: Effect.fn("SpaceStore.subscribe")(function* (id, requests) {
        const stream = streams.get(id)
        if (!stream) return false
        const subscriptions = requests.map((request) => {
          const subscription: Subscription = { covered: 0, pending: [] }
          stream.spaces.set(request.space, subscription)
          return { request, subscription }
        })
        let budget = BatchSize
        yield* Effect.forEach(
          subscriptions,
          ({ request, subscription }) =>
            Effect.gen(function* () {
              // A later subscribe of this space on the stream replaces this one and sends its own catch-up, so this
              // one stops sending as soon as it is replaced.
              const current = () => stream.spaces.get(request.space) === subscription
              const first = yield* catchUp(request.space, request.cursor, budget)
              budget = Math.max(0, budget - first.read)
              if (!subscription.pending) return
              subscription.covered = first.covered
              for (const event of first.events) if (current()) yield* stream.send(event)
              // Changes arriving while these go out join the end, so the space stays in revision order.
              for (
                let change = subscription.pending.shift();
                change && current();
                change = subscription.pending.shift()
              )
                if (change.data.revision > subscription.covered) yield* stream.send(change)
              subscription.pending = undefined
            }),
          { discard: true },
        ).pipe(
          // A subscribe that fails or is dropped before its catch-up goes out leaves nothing holding changes.
          Effect.ensuring(
            Effect.sync(() => {
              for (const { request, subscription } of subscriptions)
                if (subscription.pending && stream.spaces.get(request.space) === subscription)
                  stream.spaces.delete(request.space)
            }),
          ),
        )
        return true
      }),
      unsubscribe: (id, spaces) =>
        Effect.sync(() => {
          const stream = streams.get(id)
          for (const space of spaces) stream?.spaces.delete(space)
          return stream !== undefined
        }),
      listen: (listener) =>
        Effect.sync(() => {
          listeners.push(listener)
          return Effect.sync(() => {
            const index = listeners.indexOf(listener)
            if (index >= 0) listeners.splice(index, 1)
          })
        }),
    })
  }),
)

/** Attaches every event stream to the store, so `subscribe` can send space changes to it. */
interface Subscription {
  covered: Space.Revision
  pending: Array<Change> | undefined
}

interface Attached {
  readonly send: Send
  readonly spaces: Map<Space.Name, Subscription>
}

function change(
  space: Space.Name,
  row: { readonly key: Space.Key; readonly value: Space.Value | null; readonly revision: Space.Revision },
  created: number,
): Change {
  return row.value === null
    ? {
        id: Event.ID.create(),
        created,
        type: Space.Event.Deleted.type,
        data: { space, key: row.key, revision: row.revision },
      }
    : {
        id: Event.ID.create(),
        created,
        type: Space.Event.Updated.type,
        data: { space, key: row.key, value: row.value, revision: row.revision },
      }
}

function entries(rows: ReadonlyArray<{ readonly key: Space.Key; readonly value: Space.Value | null }>) {
  return rows.flatMap((row) => (row.value === null ? [] : [{ key: row.key, value: row.value }]))
}

function deleted(rows: ReadonlyArray<{ readonly key: Space.Key; readonly value: Space.Value | null }>) {
  return rows.flatMap((row) => (row.value === null ? [row.key] : []))
}

// `epoch.revision`, or `epoch.revision.head` while a snapshot goes out. A cursor from another epoch, or one that does
// not parse, is unusable.
function parse(epoch: string, cursor: string) {
  if (!cursor.startsWith(`${epoch}.`)) return undefined
  const parts = cursor.slice(epoch.length + 1).split(".")
  if (parts.length > 2 || !parts.every((part) => /^\d+$/u.test(part) && Number.isSafeInteger(Number(part))))
    return undefined
  return { since: Number(parts[0]), head: parts[1] === undefined ? undefined : Number(parts[1]) }
}"#;
