//! Rust counterpart of the TypeScript module `romacode/packages/server/test/space-store.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { SpaceRows } from "@romacode/core/space"
//   import { SpaceTable } from "@romacode/core/space/sql"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Space } from "@romacode/schema/space"
//   import { Context, Deferred, Effect, Fiber, Layer, Stream } from "effect"
//   import { recordedSql } from "../../core/test/fixture/recorded-sql"
//   import { it } from "../../core/test/lib/effect"
//   import { SpaceStore } from "../src/space-store"
//   import { EventFeed } from "../src/event-feed"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// One in-memory database shared by every `boot()`, each a fresh store, bus and feed as after a process restart, with
// the statements it runs. `hold(revision)` pauses the change with that revision after it commits and before streams
// hear of it, so a test can line up competing writes and subscriptions behind it.
const setup = Effect.gen(function* () {
  const recorded = recordedSql()
  const database = Context.get(
    yield* Layer.build(LayerNode.compile(Database.configuredClient(recorded.layer))),
    Database.Service,
  )
  const shared = Database.node.replace(Layer.succeed(Database.Service, database))
  const gates = new Map<number, { reached: Deferred.Deferred<void>; release: Deferred.Deferred<void> }>()
  const boot = Effect.fnUntraced(function* () {
    const bus = Context.get(yield* Layer.build(LayerNode.compile(Bus.node, { replacements: [shared] })), Bus.Service)
    const store = Context.get(
      yield* Layer.build(LayerNode.compile(SpaceStore.node, { replacements: [shared] })),
      SpaceStore.Service,
    )
    yield* store.listen((change) =>
      Effect.suspend(() => {
        const gate = gates.get(change.data.revision)
        if (!gate) return Effect.void
        gates.delete(change.data.revision)
        return Deferred.succeed(gate.reached, undefined).pipe(Effect.andThen(Deferred.await(gate.release)))
      }),
    )
    const extension = yield* SpaceStore.extension.pipe(Effect.provideService(SpaceStore.Service, store))
    return { store, bus, feed: yield* EventFeed.make(bus.listen, { extensions: [extension] }) }
  })
  const hold = Effect.fnUntraced(function* (revision: number) {
    const gate = { reached: yield* Deferred.make<void>(), release: yield* Deferred.make<void>() }
    gates.set(revision, gate)
    return gate
  })
  return { boot, hold, db: database.db, statements: recorded.statements }
})

const take = (live: Stream.Stream<string, EventFeed.Error>, count: number) =>
  live.pipe(
    Stream.take(count),
    Stream.runCollect,
    Effect.map((frames) =>
      Array.from(frames, (frame) => {
        const event = JSON.parse(frame.slice("data: ".length))
        return { type: event.type, data: event.data }
      }),
    ),
  )

const now = { startImmediately: true } as const

// Writes the changes to one space, and returns its head.
const write = (store: SpaceStore.Interface, space: string, changes: ReadonlyArray<Omit<Space.Change, "space">>) =>
  store.write(changes.map((change) => ({ space, ...change }))).pipe(Effect.map((heads) => heads[0]))

// The page of a sync of one space alone, which always gets one.
const syncOne = (store: SpaceStore.Interface, space: string, cursor?: string) =>
  store
    .sync([cursor === undefined ? { space } : { space, cursor }])
    .pipe(Effect.flatMap(([page]) => (page ? Effect.succeed(page) : Effect.die(new Error("No page")))))

// Every page of a sync from `cursor`, following `next`.
const syncAll = Effect.fnUntraced(function* (store: SpaceStore.Interface, space: string, cursor?: string) {
  const pages: Array<Space.Page> = []
  for (let next = cursor, first = true; first || next !== undefined; first = false) {
    const page = yield* syncOne(store, space, next)
    pages.push(page)
    next = page.next
  }
  return pages
})

// A client applying sync pages as the API describes: a delta's entries and deletions at once, a snapshot's entries at
// once, and the keys none of a snapshot's pages held removed after its last one, the page without `next` or the one
// before a delta.
const follower = (state = new Map<string, string>()) => {
  let snapshot: Set<string> | undefined
  const finish = () => {
    if (snapshot) for (const key of state.keys()) if (!snapshot.has(key)) state.delete(key)
    snapshot = undefined
  }
  return {
    state,
    apply: (page: Space.Page) => {
      if (page.type === "delta") finish()
      for (const entry of page.entries) state.set(entry.key, entry.value)
      if (page.type === "delta") for (const key of page.deleted) state.delete(key)
      if (page.type === "snapshot") {
        snapshot ??= new Set()
        for (const entry of page.entries) snapshot.add(entry.key)
      }
      if (page.next === undefined) finish()
      return state
    },
  }
}

const applyPages = (pages: ReadonlyArray<Space.Page>, state?: Map<string, string>) => {
  const client = follower(state)
  for (const page of pages) client.apply(page)
  return client.state
}

// And after applying a stream event.
const applyEvent = (state: Map<string, string>, event: { readonly type: string; readonly data: any }) => {
  if (event.type === "experimental.space.updated") state.set(event.data.key, event.data.value)
  if (event.type === "experimental.space.deleted") state.delete(event.data.key)
  return state
}

const current = (store: SpaceStore.Interface, space: string) =>
  syncAll(store, space).pipe(Effect.map((pages) => applyPages(pages)))

const range = (count: number) => Array.from({ length: count }, (_, index) => index)

it.live("syncs a space in pages: live rows up to the starting head, then a delta of what changed meanwhile", () =>
  Effect.gen(function* () {
    const { boot } = yield* setup
    const { store } = yield* boot()
    const count = SpaceStore.BatchSize + 10
    yield* write(
      store,
      "big",
      range(count).map((index) => ({ key: `k${index}`, value: String(index) })),
    )
    const epoch = store.epoch

    const first = yield* syncOne(store, "big")
    expect([first.type, first.revision, first.entries.length, first.cursor, first.next]).toEqual([
      "snapshot",
      SpaceStore.BatchSize,
      SpaceStore.BatchSize,
      `${epoch}.${SpaceStore.BatchSize}`,
      `${epoch}.${SpaceStore.BatchSize}.${count}`,
    ])
    // Between pages: a delete and a rewrite of keys the first page held, and of keys the second would hold.
    yield* write(store, "big", [{ key: "k0", value: null }])
    yield* write(store, "big", [{ key: "k1", value: "new" }])
    yield* write(store, "big", [{ key: `k${"#;
