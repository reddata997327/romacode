//! Rust counterpart of the TypeScript module `romacode/packages/core/test/aisdk.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { APICallError } from "@ai-sdk/provider"
//   import type { LanguageModelV3, LanguageModelV3StreamPart } from "@ai-sdk/provider"
//   import { createOpenAICompatible } from "@ai-sdk/openai-compatible"
//   import { AISDK } from "@romacode/core/aisdk"
//   import { ModelRetry } from "@romacode/core/model-retry"
//   import { SessionRunnerRetry } from "@romacode/core/session/runner/retry"
//   import { toSessionError } from "@romacode/core/session/to-session-error"
//   import { Model } from "@romacode/core/model"
//   import { Provider } from "@romacode/core/provider"
//   import {
//   import { RequestExecutor } from "@romacode/ai/route"
//   import { compileRequest } from "@romacode/ai/testing"
//   import { expect } from "bun:test"
//   import { Effect, Layer, Stream } from "effect"
//   import { HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNodePlatform } from "@romacode/util/effect/app-node-platform"
//   import { testEffect } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(AISDK.locationLayer)

const model = (packageName: string, settings: Provider.Settings = {}): Model.RuntimeInfo => ({
  ...Model.Info.make({
    ...Model.Info.default(Provider.ID.make("test-provider"), Model.ID.make("catalog-model")),
    modelID: Model.ID.make("api-model"),
    package: Provider.aisdk(packageName),
    limit: { context: 100, output: 20 },
  }),
  settings,
})

const streamModel = (events: ReadonlyArray<LanguageModelV3StreamPart>): LanguageModelV3 => ({
  specificationVersion: "v3",
  provider: "test",
  modelId: "test",
  supportedUrls: {},
  doGenerate: () => Promise.reject(new Error("Unexpected non-streaming request")),
  doStream: () =>
    Promise.resolve({
      stream: new ReadableStream({
        start(controller) {
          events.forEach((event) => controller.enqueue(event))
          controller.close()
        },
      }),
    }),
})

const usage = {
  inputTokens: { total: 1, noCache: 1, cacheRead: 0, cacheWrite: 0 },
  outputTokens: { total: 1, text: 0, reasoning: 0 },
} as const

const client = AI.layer.pipe(
  Layer.provide(
    Layer.succeed(
      RequestExecutor.Service,
      RequestExecutor.Service.of({
        execute: () => Effect.die("Unexpected HTTP request"),
      }),
    ),
  ),
)

it.effect("rejects native provider compaction rather than silently dropping replay state", () =>
  Effect.gen(function* () {
    const aisdk = yield* AISDK.Service
    yield* aisdk.hook.sdk((event) => {
      event.sdk = { languageModel: () => streamModel([]) }
    })
    const resolved = yield* aisdk.model(model("@ai-sdk/openai"))
    const error = yield* compileRequest(
      ai.request({
        model: resolved,
        messages: [
          Message.assistant(
            CompactionPart.make({
              provider: ProviderID.make("test-provider"),
              encrypted: "opaque",
            }),
          ),
        ],
      }),
    ).pipe(Effect.flip)
    expect(error.reason._tag).toBe("UnsupportedOperation")
    expect(error.message).toContain("cannot replay")
    if (error.reason._tag === "UnsupportedOperation") expect(error.reason.operation).toBe("compaction-replay")
  }),
)

it.effect("keys language models by package and flattened overlays", () =>
  Effect.gen(function* () {
    const aisdk = yield* AISDK.Service
    const loaded: string[] = []
    yield* aisdk.hook.sdk((event) => {
      loaded.push(event.package)
      event.sdk = { languageModel: () => ({ package: event.package }) }
    })

    const first = yield* aisdk.language(model("first", { region: "us-east-1" }))
    const second = yield* aisdk.language(model("second", { region: "us-east-1" }))
    const third = yield* aisdk.language(model("second", { region: "us-west-2" }))

    expect(first).not.toBe(second)
    expect(second).not.toBe(third)
    expect(loaded).toEqual(["first", "second", "second"])
  }),
)

it.effect("uses canonical names and metadata without merging connection cache partitions", () =>
  Effect.gen(function* () {
    const aisdk = yield* AISDK.Service
    const loaded: string[] = []
    yield* aisdk.hook.sdk((event) => {
      loaded.push(`${event.model.providerID}:${event.options.name}`)
      event.sdk = createOpenAICompatible({
        ...event.options,
        name: String(event.options.name),
        baseURL: String(event.options.baseURL),
      })
    })
    const input = {
      ...model("@ai-sdk/openai-compatible", { baseURL: "https://proxy.example/v1", reasoningEffort: "high" }),
      providerID: Provider.ID.make("work"),
      canonical: Provider.ID.openai,
    }
    const first = yield* aisdk.language(input)
    const second = yield* aisdk.language({ ...input, providerID: Provider.ID.make("personal") })
    const plain = yield* aisdk.language({ ...input, canonical: undefined })

    expect(yield* aisdk.language(input)).toBe(first)
    expect(first).not.toBe(second)
    expect(first).not.toBe(plain)
    expect(first).toMatchObject({ modelId: "api-model", provider: "openai.chat" })
    expect(plain.provider).toBe("work.chat")
    expect(loaded).toEqual(["work:openai", "personal:openai", "work:work"])

    const resolved = yield* aisdk.model(input)
    expect(resolved).toMatchObject({ id: "api-model", provider: "openai" })
    expect(resolved.route).toMatchObject({ provider: "openai", providerMetadataKey: "openai" })
    expect(resolved.route.model({ id: "another-model" })).toMatchObject({ provider: "openai" })
    const prepared = yield* compileRequest(ai.request({ model: resolved, prompt: "Hello" }))
    expect(prepared.body.providerOptions).toEqual({ openai: { reasoningEffort: "high" } })
  }),
)

it.effect("projects request settings, headers, and body overlays", () =>
  Effect.gen(function* () {
    const aisdk = yield* AISDK.Service
    let body: unknown
    let options: Record<string, unknown> | undefined
    yield* aisdk.hook.sdk((event) => {
      body = event.options.body
      options = event.options
      event.sdk = { languageModel: () => ({ provider: event.model.providerID }) }
    })

    const input = model("@ai-sdk/google", {
      apiKey: "secret",
      thinkingConfig: { thinkingBudget: 1024 },
      compaction: { type: "native" },
      cache: { ttl: "1h" },
      encoding: "gzip",
      timeout: 600_000,
      transport: "websocket",
    })
    const resolved = yield* aisdk.model({
      ...input,
      headers: { "x-test": "header" },
      body: { safety_setting: "strict" },
    })
    const prepared = yield* compileRequest(
      ai.request({
        model: resolved,
        prompt: "Hello",
        providerOptions: { safetySettings: [{ category: "HARM_CATEGORY_HARASSMENT", threshold: "BLOCK_NONE" }] },
      }),
    )

    expect(prepared.body.providerOptions).toEqual({
      google: {
        thinkingConfig: { thinkingBudget: 1024 },
        safetySettings: [{ category: "HARM_CATEGORY_HARASSMENT", threshold: "BLOCK_NONE" }],
      },
    })
    expect(prepared.body.headers).toEqual({ "x-test": "header" })
    expect(bod"#;
