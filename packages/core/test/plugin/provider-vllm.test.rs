//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider-vllm.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Integration } from "@romacode/core/integration"
//   import { Model } from "@romacode/core/model"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { ProviderPlugins } from "@romacode/core/plugin/provider"
//   import { make, VLLMPlugin } from "@romacode/core/plugin/provider/vllm"
//   import { Provider } from "@romacode/core/provider"
//   import { Document, Event, Info } from "@romacode/schema/config"
//   import { describe, expect } from "bun:test"
//   import { Duration, Effect, Layer, Logger, Schema } from "effect"
//   import { TestClock } from "effect/testing"
//   import { eventually } from "../lib/eventually"
//   import { testEffect } from "../lib/effect"
//   import { PluginTestLayer } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.merge(PluginTestLayer, Config.testLayer()))
const decode = Schema.decodeUnknownSync(Info)

const addPlugin = Effect.fn(function* (origin: string, interval: Duration.Input = "1 hour") {
  const plugin = yield* Plugin.Service
  const host = yield* PluginHost.make(plugin, "test")
  yield* make(origin, interval).effect(host)
})

const remoteModel = (id: string, max_model_len = 32_768, owned_by = "vllm") => ({
  id,
  object: "model",
  created: 1,
  owned_by,
  root: id,
  parent: null,
  max_model_len,
  permission: [],
})

describe("VLLMPlugin", () => {
  it.live("waits for readiness and discovers official vLLM model metadata", () =>
    Effect.acquireUseRelease(
      Effect.sync(() => {
        const state = { healthy: false, models: 0 }
        return {
          state,
          server: Bun.serve({
            port: 0,
            fetch: (request) => {
              const path = new URL(request.url).pathname
              if (path === "/health") return new Response(null, { status: state.healthy ? 200 : 503 })
              state.models++
              return Response.json({
                object: "list",
                data: [
                  remoteModel("Qwen/Qwen3-Coder", 65_536),
                  remoteModel("unknown-limit", 0),
                  remoteModel("foreign-model", 4096, "other"),
                ],
              })
            },
          }),
        }
      }),
      ({ state, server }) =>
        Effect.gen(function* () {
          const providers = yield* Provider.Service
          const modelState = yield* Model.Service
          const providerID = Provider.ID.make("vllm")
          expect(VLLMPlugin.id).toBe("romacode.provider.vllm")
          expect(ProviderPlugins.map((item) => item.id)).toContain("romacode.provider.vllm")
          yield* addPlugin(server.url.origin, "5 millis")
          yield* Effect.promise(() => Bun.sleep(20))
          expect(yield* providers.get(providerID)).toBeUndefined()
          expect(state.models).toBe(0)

          state.healthy = true
          const model = yield* eventually(
            modelState.get(providerID, Model.ID.make("Qwen/Qwen3-Coder")),
            (item) => item !== undefined,
          )
          expect(yield* providers.get(providerID)).toEqual({
            id: providerID,
            name: "vLLM",
            package: "@romacode/ai/providers/openai-compatible",
            settings: { baseURL: `${server.url.origin}/v1`, provider: "vllm", apiKey: "" },
            activation: "enabled",
          })
          expect((yield* providers.available()).map((provider) => provider.id)).toContain(providerID)
          expect(model).toMatchObject({
            modelID: "Qwen/Qwen3-Coder",
            name: "Qwen/Qwen3-Coder",
            capabilities: { tools: false, input: ["text"], output: ["text"] },
            limit: { context: 65_536, output: 32_000 },
          })
          expect(yield* modelState.get(providerID, Model.ID.make("unknown-limit"))).toMatchObject({
            limit: { context: 200_000, output: 32_000 },
          })
          expect(yield* modelState.get(providerID, Model.ID.make("foreign-model"))).toBeUndefined()
        }),
      ({ server }) => Effect.promise(() => server.stop(true)),
    ),
  )

  it.effect("waits for a slow endpoint instead of dropping its models", () =>
    Effect.acquireUseRelease(
      Effect.sync(() => {
        const arrived = Promise.withResolvers<void>()
        const release = Promise.withResolvers<void>()
        return {
          arrived,
          release,
          server: Bun.serve({
            port: 0,
            fetch: async (request) => {
              if (new URL(request.url).pathname === "/health") return new Response()
              arrived.resolve()
              await release.promise
              return Response.json({ object: "list", data: [remoteModel("slow-model")] })
            },
          }),
        }
      }),
      ({ arrived, release, server }) =>
        Effect.gen(function* () {
          const modelState = yield* Model.Service
          yield* addPlugin(server.url.origin)
          yield* Effect.promise(() => arrived.promise)
          // The request is still open after ten seconds, as it is for a remote host that is slow to connect.
          yield* TestClock.adjust("10 seconds")
          release.resolve()
          expect(
            yield* eventually(
              modelState.get(Provider.ID.make("vllm"), Model.ID.make("slow-model")),
              (model) => model !== undefined,
            ),
          ).toBeDefined()
        }),
      ({ release, server }) =>
        Effect.promise(() => {
          release.resolve()
          return server.stop(true)
        }),
    ),
  )

  it.effect("does not report a replaced endpoint's failure against the new one", () =>
    Effect.acquireUseRelease(
      Effect.sync(() => {
        const arrived = Promise.withResolvers<void>()
        const aborted = Promise.withResolvers<void>()
        return {
          arrived,
          aborted,
          slow: Bun.serve({
            port: 0,
            fetch: (request) => {
              request.signal.addEventListener("abort", () => aborted.resolve())
              arrived.resolve()
              return new Promise<Response>(() => {})
            },
          }),
          healthy: Bun.serve({
            port: 0,
            fetch: (request) =>
              new URL(request.url).pathname === "/health"
                ? new Response()
                : Response.json({ object: "list", data: [remoteModel("healthy-model")] }),
          }),
        }
      }),
      ({ arrived, aborted, slow, healthy }) =>
        Effect.gen(function* () {
          const bus = yield* Bus.Service
          const modelState = yield* Model.Service
          const config = yield* Config.Test
          const warnings: unknown[] = []
          yield* config.setEntries([configuration({ baseURL: `${slow.url.origin}/v1` })])
          yield* add"#;
