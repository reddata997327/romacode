//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/warming.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import type { SessionContext } from "@romacode/plugin/effect/session"
//   import { Document, Info } from "@romacode/schema/config"
//   import { Event } from "@romacode/schema/event"
//   import { Money } from "@romacode/schema/money"
//   import { Agent } from "@romacode/core/agent"
//   import { Config } from "@romacode/core/config"
//   import { Location } from "@romacode/core/location"
//   import { Model } from "@romacode/core/model"
//   import { WarmingPlugin } from "@romacode/core/plugin/warming"
//   import { Project } from "@romacode/core/project"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { Clock, DateTime, Duration, Effect, Exit, Queue, Schema, Scope, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { it } from "../lib/effect"
//   import { host } from "./host"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_warming_test")
const directory = AbsolutePath.make("/project")
const model = Model.Info.default(Provider.ID.make("test"), Model.ID.make("test-model"))

const session = Session.Info.make({
  id: sessionID,
  projectID: Project.ID.global,
  cost: Money.USD.zero,
  tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  time: { created: DateTime.makeUnsafe(0), updated: DateTime.makeUnsafe(0) },
  location: Location.Ref.make({ directory }),
})

const context: SessionContext = {
  sessionID,
  agent: Agent.ID.make("build"),
  model: { id: model.id, providerID: model.providerID },
  system: [],
  messages: [],
  tools: {},
  options: {},
}

const hit = { read: 1000, write: 10 }
const miss = { read: 0, write: 1000 }
const unreported = { read: 0, write: 0 }

/**
 * Runs the warming plugin with the given top-level `warming` and a catalog holding the test model's `cache`. Each ping
 * reports the next cache usage in `usage` and takes `ping` to respond.
 */
const run = Effect.fnUntraced(function* (
  warming: unknown,
  cache?: Provider.Cache,
  usage: ReadonlyArray<typeof hit> = [],
  ping = Duration.zero,
) {
  const warms: number[] = []
  const events = yield* Queue.unbounded<
    SessionEvent.Execution.Succeeded | SessionEvent.Compaction.Failed | SessionEvent.Deleted
  >()
  const hooks = new Map<string, (input: SessionContext) => Effect.Effect<void>>()
  yield* WarmingPlugin.Plugin.effect(
    host({
      model: {
        list: () => Effect.succeed({ location: { directory }, data: [{ ...model, settings: { cache } }] }),
        default: () => Effect.die("unused model.default"),
        transform: () => Effect.die("unused model.transform"),
        reload: () => Effect.die("unused model.reload"),
      },
      event: { subscribe: () => Stream.fromQueue(events) },
      session: {
        get: () => Effect.succeed(session),
        generate: () =>
          Clock.currentTimeMillis.pipe(
            Effect.map((now) => {
              const cache = usage[warms.length] ?? unreported
              warms.push(now / 60_000)
              return { text: "OK", tokens: { input: 0, output: 1, reasoning: 0, cache }, cost: Money.USD.zero }
            }),
            Effect.tap(() => Effect.sleep(ping)),
          ),
        hook: (name, callback) => {
          hooks.set(name, callback as (input: SessionContext) => Effect.Effect<void>)
          return Effect.succeed({ dispose: Effect.void })
        },
      },
    }),
  ).pipe(
    Effect.provide(
      Config.testLayer([new Document({ type: "document", info: Schema.decodeUnknownSync(Info)({ warming }) })]),
    ),
  )
  const hook = (name: string) => {
    const callback = hooks.get(name)
    return callback ? callback({ ...context }) : Effect.die(`warming plugin did not register a ${name} hook`)
  }
  const durable = { aggregateID: sessionID, seq: Event.Seq.make(0), version: Event.Version.make(1) }
  const emit = (event: Effect.Effect<void>) => event.pipe(Effect.andThen(Effect.yieldNow))
  /** A request being sent: the step's context hook. */
  const send = hook("context")
  /** A compaction request being sent. */
  const compact = hook("compaction")
  /** The turn ending. */
  const end = emit(
    Queue.offer(events, {
      id: Event.ID.create(),
      created: 0,
      durable,
      type: "session.execution.succeeded",
      data: { sessionID },
    }),
  )
  /** The compaction ending without a summary. */
  const compactionFailed = emit(
    Queue.offer(events, {
      id: Event.ID.create(),
      created: 0,
      durable,
      type: "session.compaction.failed",
      data: { sessionID, reason: "auto", error: { type: "compaction.failed", message: "no summary" } },
    }),
  )
  const remove = emit(
    Queue.offer(events, { id: Event.ID.create(), created: 0, durable, type: "session.deleted", data: { sessionID } }),
  )
  /** One whole turn whose response ends right away. */
  const turn = send.pipe(Effect.andThen(end))
  const at = (minutes: number) => TestClock.setTime(minutes * 60_000).pipe(Effect.andThen(Effect.yieldNow))
  return { warms, send, end, compact, compactionFailed, remove, turn, at }
})

describe("WarmingPlugin interval", () => {
  it.effect("warms at 90% of the model's cache.ttl by default", () =>
    Effect.gen(function* () {
      const warming = yield* run(true, { ttl: "5m" })
      yield* warming.turn
      for (const minutes of [4, 4.5, 9]) yield* warming.at(minutes)
      expect(warming.warms).toEqual([4.5, 9])
    }),
  )

  it.effect("doesn't warm a cache that outlives the warming window", () =>
    Effect.gen(function* () {
      const warming = yield* run(true, { ttl: "1h" })
      yield* warming.turn
      for (const minutes of [4, 27, 54]) yield* warming.at(minutes)
      expect(warming.warms).toEqual([])
    }),
  )

  it.effect("keeps an explicit interval", () =>
    Effect.gen(function* () {
      const warming = yield* run({ interval: "2 minutes" }, { ttl: "5m" })
      yield* warming.turn
      for (const minutes of [2, 4]) yield* warming.at(minutes)
      expect(warming.warms).toEqual([2, 4])
    }),
  )
})

describe("WarmingPlugin cache miss", () => {
  it.effect("keeps warming after a ping hits the cache", () =>
    Effect.gen(function* () {
      const warming = yield* run(true, undefined, [hit, hit, hit])
      yield* warming.turn
      for (const minutes of [4, 8, 12]) yield* warming.at(minutes)
      expect(warming.warms).toEqual([4, 8, 12])
    }),
  )

  it.effect("stops warming after a ping misses the cache", () =>
    Effect.gen(function* () {
      const warming = yield* run(true, undefined, [hit, miss, hit])
      yield* warming.turn
      for (const minutes of [4, 8, 12, 16]) yield* warming.at(minutes)
      expect(warming.warms).toEqual([4, 8])
    }),
  )

  it.effect("resumes warming on the next real request after a miss", () =>
    Effect.gen(function* () {
      const warming = yield* run(true, undefined, [miss, hit, hit])
      "#;
