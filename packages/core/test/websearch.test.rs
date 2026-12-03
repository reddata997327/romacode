//! Rust counterpart of the TypeScript module `romacode/packages/core/test/websearch.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Exit, Fiber, Scope } from "effect"
//   import { TestClock } from "effect/testing"
//   import { KV } from "@romacode/core/kv"
//   import { Bus } from "@romacode/core/bus"
//   import { WebSearch } from "@romacode/core/websearch"
//   import { Session } from "@romacode/schema/session"
//   import { SessionEvent } from "@romacode/schema/session-event"
//   import { Project } from "@romacode/schema/project"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { testEffect } from "./lib/effect"
//   import { TestWebSearch } from "./lib/websearch"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(TestWebSearch.layer)
const firstSession = Session.ID.make("ses_search_first")
const secondSession = Session.ID.make("ses_search_second")

const register = (id: string) =>
  Effect.gen(function* () {
    const websearch = yield* WebSearch.Service
    const providerID = WebSearch.ID.make(id)
    const calls: WebSearch.ProviderInput[] = []
    const failure: { cause?: unknown } = {}
    const registration = yield* websearch.transform((editor) => {
      editor.add({
        id: providerID,
        name: id.toUpperCase(),
        execute: (input) =>
          Effect.gen(function* () {
            calls.push(input)
            if (failure.cause !== undefined) return yield* Effect.fail(failure.cause)
            return [
              {
                url: `https://${id}.example.com`,
                title: input.query,
                content: `${id}: ${input.query}`,
                time: {},
              },
            ]
          }),
      })
    })
    return { providerID, calls, failure, dispose: registration.dispose }
  })

describe("WebSearch", () => {
  it.effect("executes an explicit provider without changing the default", () =>
    Effect.gen(function* () {
      yield* register("exa")
      const parallel = yield* register("parallel")
      const websearch = yield* WebSearch.Service
      const test = yield* TestWebSearch.Service

      expect(yield* websearch.query({ query: "effect", providerID: parallel.providerID })).toEqual(
        new WebSearch.Response({
          providerID: parallel.providerID,
          results: [
            {
              url: "https://parallel.example.com",
              title: "effect",
              content: "parallel: effect",
              time: {},
            },
          ],
        }),
      )
      expect((yield* websearch.query({ query: "default" }).pipe(Effect.flip))._tag).toBe("WebSearch.ProviderRequired")
      expect(parallel.calls).toEqual([{ query: "effect" }])
      expect(test.queries).toEqual([{ query: "effect", providerID: parallel.providerID }, { query: "default" }])
    }),
  )

  it.effect("uses the default set by a transform", () =>
    Effect.gen(function* () {
      yield* register("exa")
      const parallel = yield* register("parallel")
      const websearch = yield* WebSearch.Service
      yield* websearch.transform((editor) => editor.default.set(parallel.providerID))

      expect((yield* websearch.query({ query: "configured" })).providerID).toBe(parallel.providerID)
    }),
  )

  it.effect("reloads active transforms from their current source", () =>
    Effect.gen(function* () {
      const exa = yield* register("exa")
      const parallel = yield* register("parallel")
      const websearch = yield* WebSearch.Service
      const source = { providerID: exa.providerID }
      yield* websearch.transform((editor) => editor.default.set(source.providerID))

      expect((yield* websearch.default())?.id).toBe(exa.providerID)
      source.providerID = parallel.providerID
      yield* websearch.reload()
      expect((yield* websearch.default())?.id).toBe(parallel.providerID)
    }),
  )

  it.effect("persists the selected provider in KV", () =>
    Effect.gen(function* () {
      const parallel = yield* register("parallel")
      const websearch = yield* WebSearch.Service
      const kv = yield* KV.Service

      yield* websearch.select(parallel.providerID)

      expect(yield* kv.get(WebSearch.ProviderKey)).toBe(parallel.providerID)
      expect((yield* websearch.query({ query: "remembered" })).providerID).toBe(parallel.providerID)
    }),
  )

  it.effect("keeps config transforms above the persisted selection", () =>
    Effect.gen(function* () {
      const exa = yield* register("exa")
      const parallel = yield* register("parallel")
      const websearch = yield* WebSearch.Service
      yield* websearch.select(parallel.providerID)
      yield* websearch.transform((editor) => editor.default.set(exa.providerID))

      expect((yield* websearch.query({ query: "configured" })).providerID).toBe(exa.providerID)
    }),
  )

  it.effect("keeps the random provider across queries, default lookups, and reloads", () =>
    Effect.gen(function* () {
      yield* register("exa")
      yield* register("parallel")
      const websearch = yield* WebSearch.Service
      yield* websearch.transform((editor) => editor.default.set("random"))

      const first = yield* websearch.query({ query: "first" })
      expect(["exa", "parallel"]).toContain(first.providerID)
      expect((yield* websearch.default())?.id).toBe(first.providerID)
      yield* websearch.reload()
      const results = yield* Effect.all(
        Array.from({ length: 10 }, () => websearch.query({ query: "next" })),
        { concurrency: "unbounded" },
      )
      expect(results.every((result) => result.providerID === first.providerID)).toBe(true)
    }),
  )

  it.effect("preserves persisted random selection and keeps its provider", () =>
    Effect.gen(function* () {
      yield* register("exa")
      yield* register("parallel")
      const websearch = yield* WebSearch.Service
      const kv = yield* KV.Service
      yield* kv.set(WebSearch.ProviderKey, "random")
      const first = yield* websearch.query({ query: "legacy" })
      expect((yield* websearch.query({ query: "sticky" })).providerID).toBe(first.providerID)
      yield* websearch.select("random")
      expect(yield* kv.get(WebSearch.ProviderKey)).toBe("random")
      expect((yield* websearch.query({ query: "canonical" })).providerID).toBe(first.providerID)
    }),
  )
  it.effect("fails over on rate limits with random and keeps the replacement after cooldown", () =>
    Effect.gen(function* () {
      const exa = yield* register("exa")
      const parallel = yield* register("parallel")
      const websearch = yield* WebSearch.Service
      yield* websearch.transform((editor) => editor.default.set("random"))
      const first = yield* websearch.query({ query: "first" })
      const limited "#;
