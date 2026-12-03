//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/resilience-cache.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { describe, expect } from "bun:test"
//   import BunSqlite from "bun:sqlite"
//   import { ConfigMCP } from "@romacode/schema/config/mcp"
//   import { Database } from "@romacode/core/database/database"
//   import { McpResilience } from "@romacode/core/mcp/resilience"
//   import { McpPool } from "@romacode/core/mcp/pool"
//   import { Integration } from "@romacode/core/integration"
//   import { Hash } from "@romacode/util/hash"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { KV } from "@romacode/core/kv"
//   import { KVTable } from "@romacode/core/kv/sql"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Clock, Context, Deferred, Effect, Fiber, Layer } from "effect"
//   import { TestClock } from "effect/testing"
//   import { tmpdirScoped } from "../fixture/tmpdir"
//   import { drain } from "../lib/clock"
//   import { TestDatabase } from "../lib/database"
//   import { testEffect } from "../lib/effect"
//   import { fakeStdio } from "./fixture/fake-stdio"
//   import { serve } from "./fixture/http"
//   import { DIRECTORIES, remote, until, worldWith, type Place } from "./harness"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)
const echo = (place: Place) => place.mcp.callTool({ server: "fixture", name: "echo" })

describe("saved MCP tools", () => {
  it.effect("offers saved tools before connecting, seeds a new directory, and isolates changed configs", () =>
    Effect.gen(function* () {
      const fake = fakeStdio()
      const cache = yield* tmpdirScoped()
      const database = path.join(cache.path, "romacode.db")
      const config = new ConfigMCP.Local({
        type: "local",
        command: ["fake-mcp"],
        protocol: "legacy",
        environment: { TOKEN: "do-not-store" },
      })
      const first = yield* (yield* worldWith({ database })).open({
        servers: { fixture: config },
        environment: fake.environment,
        flags: "mcp_resilience",
      })
      yield* first.settled("fixture")
      const listed = yield* first.mcp.tools()
      yield* first.close

      const gate = yield* Deferred.make<void>()
      yield* Effect.addFinalizer(() => Deferred.succeed(gate, undefined))
      fake.state.gate = gate
      const second = yield* (yield* worldWith({ database })).open({
        directory: DIRECTORIES[1],
        servers: { fixture: config },
        environment: fake.environment,
        flags: "mcp_resilience",
      })
      // The second process has not listed yet: this came from the first process's saved fallback for a new directory.
      expect(yield* second.mcp.tools()).toEqual(listed)
      yield* until(
        "the second spawn",
        Effect.sync(() => fake.state.spawns),
        (spawns) => spawns === 2,
      )

      fake.state.broken = "offline"
      yield* Deferred.succeed(gate, undefined)
      yield* until("the failed start", second.status("fixture"), (status) => status?.status === "failed")
      expect(yield* second.mcp.tools()).toEqual(listed)
      yield* echo(second).pipe(Effect.flip)
      expect(fake.state.spawns).toBe(2)

      fake.state.broken = undefined
      yield* TestClock.adjust("1 second")
      expect((yield* echo(second)).isError).toBe(false)
      expect(fake.state.spawns).toBe(3)

      const sqlite = new BunSqlite(database)
      const rows = sqlite.query("SELECT key, value FROM kv WHERE key LIKE 'mcp/tools/%'").all()
      sqlite.close()
      expect(rows.length).toBeGreaterThanOrEqual(2)
      expect(JSON.stringify(rows)).not.toContain("do-not-store")

      const changed = new ConfigMCP.Local({ ...config, environment: { TOKEN: "different" } })
      const thirdGate = yield* Deferred.make<void>()
      yield* Effect.addFinalizer(() => Deferred.succeed(thirdGate, undefined))
      fake.state.gate = thirdGate
      const third = yield* (yield* worldWith({ database })).open({
        servers: { fixture: changed },
        environment: fake.environment,
        flags: "mcp_resilience",
      })
      yield* drain
      expect(yield* third.mcp.tools()).toEqual([])
      yield* Deferred.succeed(thirdGate, undefined)
      yield* third.settled("fixture")
      expect(yield* third.mcp.tools()).toEqual(listed)
    }),
  )

  it.effect("prunes expired and malformed saved entries", () =>
    Effect.gen(function* () {
      const cache = yield* tmpdirScoped()
      const database = path.join(cache.path, "romacode.db")
      // Bootstrap the schema before inserting rows directly to exercise the next service's pruning pass.
      yield* (yield* worldWith({ database })).open({ servers: {}, flags: "-mcp_resilience" })
      const now = yield* Clock.currentTimeMillis
      const sqlite = new BunSqlite(database)
      const insert = sqlite.query("INSERT INTO kv (key, value, time_created, time_updated) VALUES (?, ?, ?, ?)")
      const saved = (updated: number) =>
        JSON.stringify(McpResilience.encodeSaved({ updated, tools: [], instructions: "saved" }))
      insert.run(
        "mcp/tools/expired",
        saved(now - McpResilience.SAVED_TTL_MS - 1),
        now - McpResilience.SAVED_TTL_MS - 1,
        now - McpResilience.SAVED_TTL_MS - 1,
      )
      insert.run("mcp/tools/recent", saved(now), now, now)
      insert.run("mcp/tools/malformed", JSON.stringify({ nope: true }), now, now)
      insert.run("unrelated", JSON.stringify({ keep: true }), now, now)

      yield* (yield* worldWith({ database })).open({ servers: {}, flags: "mcp_resilience" })
      const keys = () =>
        sqlite
          .query<{ key: string }, []>("SELECT key FROM kv")
          .all()
          .map((row) => row.key)
      yield* until("the pruning", Effect.sync(keys), (current) => !current.includes("mcp/tools/expired"))
      expect(new Set(keys())).toEqual(new Set(["mcp/tools/recent", "unrelated"]))
      sqlite.close()
    }),
  )

  it.effect("serializes saves so a later skills change cannot overtake them", () =>
    Effect.gen(function* () {
      const server = yield* serve({ era: "modern", skills: true })
      const gate = yield* Deferred.make<void>()
      yield* Effect.addFinalizer(() => Deferred.succeed(gate, undefined))
      const seen: KV.Value[] = []
      const delayed = (real: KV.Interface) =>
        KV.Service.of({
          ...real,
          set: (key, value) => {
            seen.push(value)
            const write = real.set(key, value)
            return seen.length === 1 ? Deferred.await(gate).pipe(Effect.andThen(write)) : write
          },
        })
      const place = yield* (yield* worldWith()).open({
        servers: { fixture: remote(server.url) },
        flags: "mcp_skills,mcp_resilience",
        kv: delayed,
      })

      yield* until(
        "the first save",
        Effect.sync(() => seen.length),
        (length) => length === 1,
      )
      expect(JSON.stringify(seen[0])).toContain("instructions")
      expect(seen.length).toBe(1)
      yield* Deferred.succeed(gate, undefined)
      yield* until(
        "the skills save",
        Effect.sync(() => seen.length),
        (length) => length >= 2,
      )
      expect(JSON.stringify(seen.at(-1))).toContain('"instructions":null')
      yield* "#;
