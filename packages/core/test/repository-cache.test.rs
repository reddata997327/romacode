//! Rust counterpart of the TypeScript module `romacode/packages/core/test/repository-cache.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, setDefaultTimeout } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { pathToFileURL } from "url"
//   import { Clock, Duration, Effect, Layer } from "effect"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Global } from "@romacode/util/global"
//   import { Repository } from "@romacode/core/repository"
//   import { RepositoryCache } from "@romacode/core/repository-cache"
//   import { Database } from "@romacode/core/database/database"
//   import { KV } from "@romacode/core/kv"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { branch, commit, git, read, withRemote } from "./fixture/git"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)

// Cold Git setup and cloning can exceed Bun's five-second default on Windows.
setDefaultTimeout(30_000)

describe("RepositoryCache", () => {
  it.live("persists the daily throttle across cache recreation and serializes competing refreshes", () =>
    withRemote((fixture) =>
      Effect.gen(function* () {
        const initial = yield* Effect.gen(function* () {
          const cache = yield* RepositoryCache.Service
          return yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })
        }).pipe(Effect.provide(cacheLayer(fixture.root)))
        expect(initial.status).toBe("cloned")
        yield* Effect.promise(() => commit(fixture.source, "two\n", "advance main"))

        yield* Effect.gen(function* () {
          const cache = yield* RepositoryCache.Service
          const kv = yield* KV.Service
          expect((yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })).status).toBe("cached")
          expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("one\n")
          const yesterday = (yield* Clock.currentTimeMillis) - Duration.toMillis(Duration.days(1))
          yield* kv.set(`repository-cache:${initial.localPath}`, { attemptedAt: yesterday })
        }).pipe(Effect.provide(cacheLayer(fixture.root)))

        const results = yield* Effect.all(
          [0, 1].map(() =>
            Effect.gen(function* () {
              const cache = yield* RepositoryCache.Service
              return yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })
            }).pipe(Effect.provide(cacheLayer(fixture.root))),
          ),
          { concurrency: "unbounded" },
        )
        expect(results.map((result) => result.status).toSorted()).toEqual(["cached", "refreshed"])
        expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("two\n")

        // A missing checkout must be recreated even when the persisted timestamp is recent.
        yield* Effect.promise(() => fs.rm(initial.localPath, { recursive: true }))
        yield* Effect.gen(function* () {
          const cache = yield* RepositoryCache.Service
          expect((yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })).status).toBe("cloned")
        }).pipe(Effect.provide(cacheLayer(fixture.root)))
        expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("two\n")
      }),
    ),
  )

  it.live("honors legacy attempt records while allowing forced refreshes", () =>
    withRemote((fixture) =>
      Effect.gen(function* () {
        const cache = yield* RepositoryCache.Service
        const kv = yield* KV.Service
        const initial = yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })
        yield* Effect.promise(() => commit(fixture.source, "two\n", "advance main"))

        // Persisted records from older versions include an unused success timestamp.
        yield* kv.set(`repository-cache:${initial.localPath}`, {
          attemptedAt: yield* Clock.currentTimeMillis,
          refreshedAt: 0,
        })
        expect((yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })).status).toBe("cached")
        expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("one\n")

        expect((yield* cache.ensure({ reference: fixture.reference, refresh: true })).status).toBe("refreshed")
        expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("two\n")
        expect((yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })).status).toBe("cached")
      }).pipe(Effect.provide(cacheLayer(fixture.root))),
    ),
  )

  it.live("throttles failed refresh attempts until the next interval", () =>
    withRemote((fixture) =>
      Effect.gen(function* () {
        const cache = yield* RepositoryCache.Service
        const kv = yield* KV.Service
        const initial = yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })
        const key = `repository-cache:${initial.localPath}`
        const yesterday = (yield* Clock.currentTimeMillis) - Duration.toMillis(Duration.days(1))
        yield* kv.set(key, { attemptedAt: yesterday })
        yield* Effect.promise(() =>
          fs.rename(path.join(fixture.root, "origin.git"), path.join(fixture.root, "offline.git")),
        )

        const error = yield* Effect.flip(cache.ensure({ reference: fixture.reference, refresh: "daily" }))
        expect(error).toBeInstanceOf(RepositoryCache.FetchFailedError)
        expect((yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })).status).toBe("cached")
        expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("one\n")

        yield* Effect.promise(async () => {
          await fs.rename(path.join(fixture.root, "offline.git"), path.join(fixture.root, "origin.git"))
          await commit(fixture.source, "two\n", "advance main")
        })
        yield* kv.set(key, { attemptedAt: yesterday })
        expect((yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })).status).toBe("refreshed")
        expect(yield* read(path.join(initial.localPath, "README.md"))).toBe("two\n")
      }).pipe(Effect.provide(cacheLayer(fixture.root))),
    ),
  )

  it.live("refreshes existing untracked checkouts and keeps branch freshness independent", () =>
    withRemote((fixture) =>
      Effect.gen(function* () {
        const cache = yield* RepositoryCache.Service
        const kv = yield* KV.Service
        yield* Effect.promise(() => branch(fixture.source, "feature", "feature\n"))
        const main = yield* cache.ensure({ reference: fixture.reference, refresh: "daily" })
        const feature = yield* cache.ensure({ reference: fixture.reference, branch: "feature", refresh: "daily" })
        yield* kv.remove(`repository-cache:${feature.localPath}`)
        yield* Effect.promise(() => commit(fixture.source, "new feature\n", "advance feature"))

        expect(("#;
