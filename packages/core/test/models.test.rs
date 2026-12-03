//! Rust counterpart of the TypeScript module `romacode/packages/core/test/models.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Money } from "@romacode/schema/money"
//   import { Effect, Exit, Fiber, Layer, Ref, Scope, Stream, Tracer } from "effect"
//   import { TestClock } from "effect/testing"
//   import { HttpClient, HttpClientResponse } from "effect/http"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNodePlatform } from "@romacode/util/effect/app-node-platform"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Bus } from "@romacode/core/bus"
//   import { KV } from "@romacode/core/kv"
//   import { Location } from "@romacode/core/location"
//   import { Model } from "@romacode/core/model"
//   import { bodyDigest, ModelsDev } from "@romacode/core/models-dev"
//   import { committedSnapshot, compileModelsSnapshot } from "../script/models-snapshot"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { SessionUsage } from "@romacode/core/session/usage"
//   import { location } from "./fixture/location"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const cacheKey = "models-dev:v4:catalog"
const metaKey = `${cacheKey}:meta`

test("normalizes permissive interleaved values to compatibility", () => {
  expect(Model.compatibility("reasoning_text")).toEqual({ reasoningField: "reasoning_text" })
  expect(Model.compatibility({ field: "vendor_reasoning" })).toEqual({ reasoningField: "vendor_reasoning" })
  expect(Model.compatibility(true)).toBeUndefined()
  expect(Model.compatibility(false)).toBeUndefined()
})

// A chat model in the models.dev v2 shape, served over one OpenAI-compatible API.
const sourceModel = (id: string, input: Record<string, unknown> = {}) => ({
  id,
  type: "chat",
  name: id,
  description: "A model",
  release_date: "2026-01-01",
  modalities: { input: ["text"], output: ["text"] },
  capabilities: { tools: { supported: true }, reasoning: { supported: false }, temperature: true },
  limit: { context: 128000, output: 8192 },
  api: {
    "chat-completions": {
      base_url: "https://api.example.test/v1",
      sdk: { aisdk: "@ai-sdk/openai-compatible", romacodeai: "@romacode/ai/providers/openai-compatible" },
    },
  },
  ...input,
})

const fixture = {
  acme: {
    id: "acme",
    name: "Acme",
    env: ["ACME_API_KEY"],
    models: {
      "acme-1": sourceModel("acme-1", {
        name: "Acme One",
        api: {
          "chat-completions": {
            base_url: "https://api.acme.test/v1",
            sdk: { aisdk: "@ai-sdk/openai-compatible", romacodeai: "@romacode/ai/providers/openai-compatible" },
            compatibility: { reasoning_field: "vendor_reasoning" },
          },
        },
      }),
    },
  },
}

const zeroCost = [
  {
    input: Money.USDPerMillionTokens.zero,
    output: Money.USDPerMillionTokens.zero,
    cache: { read: Money.USDPerMillionTokens.zero, write: Money.USDPerMillionTokens.zero },
  },
]

const fixtureSnapshot = [
  {
    info: {
      id: Provider.ID.make("acme"),
      name: "Acme",
      activation: "auto",
      package: "@romacode/ai/providers/openai-compatible",
      settings: { baseURL: "https://api.acme.test/v1" },
    },
    models: [
      {
        id: Model.ID.make("acme-1"),
        modelID: Model.ID.make("acme-1"),
        providerID: Provider.ID.make("acme"),
        type: "chat",
        name: "Acme One",
        compatibility: { reasoningField: "vendor_reasoning" },
        family: undefined,
        package: undefined,
        settings: { provider: "acme" },
        capabilities: { tools: true, input: ["text"], output: ["text"], temperature: true },
        variants: [],
        time: { released: Date.parse("2026-01-01") },
        cost: zeroCost,
        status: "active",
        enabled: true,
        limit: { context: 128000, input: undefined, output: 8192 },
        headers: undefined,
        body: undefined,
      },
    ],
    environment: ["ACME_API_KEY"],
  },
] satisfies readonly ModelsDev.Snapshot[]

const fixture2 = {
  beta: {
    id: "beta",
    name: "Beta",
    env: ["BETA_API_KEY"],
    models: {
      "beta-1": sourceModel("beta-1", {
        name: "Beta One",
        release_date: "2026-02-01",
        capabilities: { tools: { supported: false }, reasoning: { supported: false }, temperature: false },
        limit: { context: 64000, output: 4096 },
      }),
    },
  },
}

const fixture2Snapshot = [
  {
    info: {
      id: Provider.ID.make("beta"),
      name: "Beta",
      activation: "auto",
      package: "@romacode/ai/providers/openai-compatible",
      settings: { baseURL: "https://api.example.test/v1" },
    },
    models: [
      {
        id: Model.ID.make("beta-1"),
        modelID: Model.ID.make("beta-1"),
        providerID: Provider.ID.make("beta"),
        type: "chat",
        name: "Beta One",
        compatibility: undefined,
        family: undefined,
        package: undefined,
        settings: { provider: "beta" },
        capabilities: { tools: false, input: ["text"], output: ["text"], temperature: false },
        variants: [],
        time: { released: Date.parse("2026-02-01") },
        cost: zeroCost,
        status: "active",
        enabled: true,
        limit: { context: 64000, input: undefined, output: 4096 },
        headers: undefined,
        body: undefined,
      },
    ],
    environment: ["BETA_API_KEY"],
  },
] satisfies readonly ModelsDev.Snapshot[]

interface MockState {
  body: string
  status: number
  etag?: string
  calls: Array<{ url: string; userAgent: string | null; ifNoneMatch?: string }>
}

const makeMockClient = (state: Ref.Ref<MockState>) =>
  HttpClient.make((request) =>
    Effect.gen(function* () {
      yield* Ref.update(state, (s) => ({
        ...s,
        calls: [
          ...s.calls,
          {
            url: request.url,
            userAgent: request.headers["user-agent"] ?? null,
            ifNoneMatch: request.headers["if-none-match"],
          },
        ],
      }))
      const s = yield* Ref.get(state)
      return HttpClientResponse.fromWeb(
        request,
        new Response(s.status === 304 ? null : s.body, {
          status: s.status,
          headers: s.etag ? { etag: s.etag } : {},
        }),
      )
    }),
  )

interface MockCache {
  readonly values: Map<string, KV.Value>
  readonly reads: string[]
}

const makeMockKV = (cache: MockCache, failWrite = false) =>
  Layer.mock(KV.Service, {
    get: (key) =>
      Effect.sync(() => {
        cache.reads.push(key)
        return cache.values.get(key)
      }),
    set: failWrite
      ? () => Effect.die(new Error('Failed query: insert into "kv"'))
      : (key, value) => Effect.sync(() => cache.values.set(key, value)).pipe(Effect.asVoid),
    remove: (key) => Effect.sync(() => cache.values.delete(key)).pipe(Effect.asVoid),
  })

const buildLayer = (
  state: Ref.Ref<MockState>,
  cache: MockCache,
  options: ModelsDev.Options = { fetch: false },
  failWrite = false,
) =>
  // Layer.fresh is required because the ModelsDev implementation is a module-level Layer constant,
  // and Effect.provide uses a proce"#;
