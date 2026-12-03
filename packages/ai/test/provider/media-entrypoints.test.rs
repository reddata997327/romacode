//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/media-entrypoints.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer } from "effect"
//   import { AI, ai, type DecisionModel, type EmbeddingModel, type ImageModel, type VideoModel } from "../../src/effect.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, observe, type Call } from "../lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const shared = { headers: { "x-test": "yes" }, body: { extra: true } }

// Every request is answered with a 400, so each case only checks what the entrypoint sent.
const record = (calls: Array<Call>) =>
  dynamicResponse((input) => observe(calls, input).pipe(Effect.as(input.respond("{}", { status: 400 }))))

const sentImage = (model: ImageModel) =>
  Effect.gen(function* () {
    const calls: Array<Call> = []
    yield* ai.image
      .generate({ model, prompt: "A red circle" })
      .pipe(Effect.exit, Effect.provide(AI.layer.pipe(Layer.provide(record(calls)))))
    return calls
  })

const sentVideo = (model: VideoModel) =>
  Effect.gen(function* () {
    const calls: Array<Call> = []
    yield* ai.video
      .start({ model, prompt: "A red circle" })
      .pipe(Effect.exit, Effect.provide(AI.layer.pipe(Layer.provide(record(calls)))))
    return calls
  })

const sentDecision = (model: DecisionModel) =>
  Effect.gen(function* () {
    const calls: Array<Call> = []
    yield* ai.decision
      .generate({
        model,
        input: [{ type: "text", text: "The sky is red." }],
        questions: [{ name: "red", type: "predicate", instructions: "Is the sky red?" }],
      })
      .pipe(Effect.exit, Effect.provide(AI.layer.pipe(Layer.provide(record(calls)))))
    return calls
  })

const sentEmbedding = (model: EmbeddingModel) =>
  Effect.gen(function* () {
    const calls: Array<Call> = []
    yield* ai.embedding
      .generate({ model, values: ["The sky is red."] })
      .pipe(Effect.exit, Effect.provide(AI.layer.pipe(Layer.provide(record(calls)))))
    return calls
  })

interface Case<Model> {
  readonly name: string
  readonly load: () => Promise<Model>
  readonly url: string
  readonly auth: readonly [string, string]
  readonly headers?: Record<string, string | null>
  readonly provider?: string
  /** The model id is in the URL instead of the JSON body. */
  readonly modelInURL?: boolean
  /** Cloudflare's Run API nests the System One body, and so the `body` setting, under `input`. */
  readonly bodyInInput?: boolean
}

const expectRequest = (
  calls: ReadonlyArray<Call>,
  model: ImageModel | VideoModel | DecisionModel | EmbeddingModel,
  entry: Case<unknown>,
) => {
  expect(calls).toHaveLength(1)
  const call = calls[0]
  expect(call.url).toBe(entry.url)
  expect(call.headers.get(entry.auth[0])).toBe(entry.auth[1])
  expect(call.headers.get("x-test")).toBe("yes")
  for (const [key, value] of Object.entries(entry.headers ?? {})) expect(call.headers.get(key)).toBe(value)
  const body = JSON.parse(call.body)
  expect((entry.bodyInInput ? body.input : body).extra).toBe(true)
  if (!entry.modelInURL) expect(body.model).toBe(model.id)
  if (entry.provider) expect<string>(model.provider).toBe(entry.provider)
}

const images: ReadonlyArray<Case<ImageModel>> = [
  {
    name: "openai-compatible",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/openai-compatible/images")
      return model("qwen-image", {
        ...shared,
        apiKey: "regolo-key",
        baseURL: "https://api.regolo.test/v1",
        provider: "regolo-ai",
      })
    },
    url: "https://api.regolo.test/v1/images/generations",
    auth: ["authorization", "Bearer regolo-key"],
    provider: "regolo-ai",
  },
  {
    name: "openai",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/openai/images")
      return model("gpt-image-2", { ...shared, apiKey: "openai-key", organization: "org-1" })
    },
    url: "https://api.openai.com/v1/images/generations",
    auth: ["authorization", "Bearer openai-key"],
    headers: { "openai-organization": "org-1" },
  },
  {
    name: "openrouter",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/openrouter/images")
      return model("openai/gpt-image-2", { ...shared, apiKey: "openrouter-key" })
    },
    url: "https://openrouter.ai/api/v1/images/generations",
    auth: ["authorization", "Bearer openrouter-key"],
    provider: "openrouter",
  },
  {
    name: "vercel-ai-gateway",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/vercel-ai-gateway/images")
      return model("openai/gpt-image-2", { ...shared, apiKey: "vercel-key" })
    },
    url: "https://ai-gateway.vercel.sh/v1/images/generations",
    auth: ["authorization", "Bearer vercel-key"],
    provider: "vercel-ai-gateway",
  },
  {
    name: "digitalocean",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/digitalocean/images")
      return model("openai-gpt-image-1", { ...shared, apiKey: "do-key" })
    },
    url: "https://inference.do-ai.run/v1/images/generations",
    auth: ["authorization", "Bearer do-key"],
    provider: "digitalocean",
  },
  {
    name: "azure",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/azure/images")
      return model("gpt-image-2", { ...shared, apiKey: "azure-key", resourceName: "fixture" })
    },
    url: "https://fixture.openai.azure.com/openai/v1/images/generations?api-version=v1",
    auth: ["api-key", "azure-key"],
    headers: { authorization: null },
    provider: "azure",
  },
  {
    name: "meta",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/meta/images")
      return model("muse-image-1.0", { ...shared, apiKey: "meta-key" })
    },
    url: "https://api.meta.ai/v1/images/generations",
    auth: ["authorization", "Bearer meta-key"],
  },
  {
    name: "xai",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/xai/images")
      return model("grok-imagine-image", { ...shared, apiKey: "xai-key" })
    },
    url: "https://api.x.ai/v1/images/generations",
    auth: ["authorization", "Bearer xai-key"],
  },
  {
    name: "zai",
    load: async () => {
      const { model } = await import("@romacode/ai/providers/zai/images")
      return model("glm-image", { ...shared, apiKey: "zai-key", base"#;
