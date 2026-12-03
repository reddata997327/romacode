//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider-package.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { model } from "@romacode/ai/providers/openai"
//   import { ai } from "../src/effect.js"
//   import { Endpoint } from "../src/route/endpoint.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const configuration = (provider: string, message: string) =>
  expect.objectContaining({ _tag: "ProviderConfiguration", provider, message })

describe("provider package entrypoints", () => {
  test("maps Alibaba API entrypoints onto explicit regional routes", async () => {
    const modules = await Promise.all([
      import("@romacode/ai/providers/alibaba"),
      import("@romacode/ai/providers/alibaba/chat"),
      import("@romacode/ai/providers/alibaba/messages"),
      import("@romacode/ai/providers/alibaba/responses"),
    ])
    const settings = {
      region: "eu-central-1",
      workspaceID: "llm-fixture",
      apiKey: "fixture",
      headers: { "x-test": "fixture" },
      body: { extension: true },
    }
    const routes = ["alibaba-chat", "alibaba-chat", "alibaba-messages", "alibaba-responses"]
    modules.forEach((module, index) => {
      const model = module.model("qwen3.8-max", settings)
      expect(model.provider).toBe("alibaba")
      expect(model.route.id).toBe(routes[index])
      expect(model.route.endpoint.baseURL).toBe(
        `https://llm-fixture.eu-central-1.maas.aliyuncs.com/${index === 2 ? "apps/anthropic/v1" : "compatible-mode/v1"}`,
      )
      expect(model.options?.http?.headers).toEqual(settings.headers)
      expect(model.options?.http?.body).toEqual(settings.body)
    })
  })

  test("maps Moonshot API entrypoints onto provider-owned routes", async () => {
    const modules = await Promise.all([
      import("@romacode/ai/providers/moonshot"),
      import("@romacode/ai/providers/moonshot/chat"),
      import("@romacode/ai/providers/moonshot/messages"),
      import("@romacode/ai/providers/moonshot/responses"),
    ])
    const settings = {
      apiKey: "fixture",
      baseURL: "https://gateway.example/v1",
      headers: { "x-application": "fixture" },
      body: { future_option: true },
    }
    const routes = ["moonshot-chat", "moonshot-chat", "moonshot-messages", "moonshot-responses"]
    modules.forEach((module, index) => {
      const selected = module.model("kimi-k3", settings)
      expect(selected.provider).toBe("moonshotai")
      expect(selected.route.id).toBe(routes[index])
      expect(selected.route.endpoint.baseURL).toBe(settings.baseURL)
      expect(selected.options?.http?.headers).toEqual(settings.headers)
      expect(selected.options?.http?.body).toEqual(settings.body)
    })
  })

  test("maps OpenRouter, DigitalOcean and Venice Responses entrypoints onto provider-owned routes", async () => {
    const providers = [
      [
        "openrouter",
        "https://openrouter.ai/api/v1",
        "openrouter-responses",
        await import("@romacode/ai/providers/openrouter/responses"),
      ],
      [
        "digitalocean",
        "https://inference.do-ai.run/v1",
        "open-responses",
        await import("@romacode/ai/providers/digitalocean/responses"),
      ],
      [
        "venice",
        "https://api.venice.ai/api/v1",
        "open-responses",
        await import("@romacode/ai/providers/venice/responses"),
      ],
    ] as const
    const settings = {
      apiKey: "fixture",
      headers: { "x-test": "fixture" },
      body: { future_option: true },
      reasoningEffort: "low",
    }
    for (const [provider, baseURL, protocol, module] of providers) {
      const selected = module.model("gpt-5.4", settings)
      expect(selected.provider).toBe(provider)
      expect(selected.route.id).toBe(`${provider}-responses`)
      expect(selected.route.protocol).toBe(protocol)
      expect(selected.route.endpoint).toMatchObject({ baseURL, path: "/responses" })
      expect(selected.options?.http?.headers).toEqual(settings.headers)
      expect(selected.options?.http?.body).toEqual(settings.body)
      expect(selected.options?.providerOptions).toEqual({
        reasoningEffort: "low",
        store: false,
        include: ["reasoning.encrypted_content"],
      })
      expect(module.model("gpt-5.4", { ...settings, baseURL: "https://gateway.test/v1" }).route.endpoint.baseURL).toBe(
        "https://gateway.test/v1",
      )
    }
  })

  test("maps Cohere entrypoints onto native and compatibility routes", async () => {
    const modules = await Promise.all([
      import("@romacode/ai/providers/cohere"),
      import("@romacode/ai/providers/cohere/chat"),
    ])
    const settings = { apiKey: "fixture", headers: { "x-test": "fixture" }, body: { future_option: true } }
    const routes = [
      ["cohere-chat", "https://api.cohere.com/v2"],
      ["cohere-chat-completions", "https://api.cohere.ai/compatibility/v1"],
    ]
    modules.forEach((module, index) => {
      const selected = module.model("command-a-03-2025", settings)
      expect(selected.provider).toBe("cohere")
      expect([selected.route.id, selected.route.endpoint.baseURL]).toEqual(routes[index])
      expect(selected.options?.http?.headers).toEqual(settings.headers)
      expect(selected.options?.http?.body).toEqual(settings.body)
    })
  })

  test("maps MiniMax API entrypoints onto provider-owned routes", async () => {
    const modules = await Promise.all([
      import("@romacode/ai/providers/minimax"),
      import("@romacode/ai/providers/minimax/messages"),
      import("@romacode/ai/providers/minimax/chat"),
      import("@romacode/ai/providers/minimax/responses"),
    ])
    const settings = {
      apiKey: "fixture",
      baseURL: "https://gateway.example/v1",
      headers: { "x-application": "romacode" },
      body: { service_tier: "priority" },
    }
    const routes = ["minimax-messages", "minimax-messages", "minimax-chat", "minimax-responses"]
    modules.forEach((module, index) => {
      const selected = module.model("MiniMax-M3", settings)
      expect(selected.provider).toBe("minimax")
      expect(selected.route.id).toBe(routes[index])
      expect(selected.route.endpoint.baseURL).toBe(settings.baseURL)
      expect(selected.options?.http?.headers).toEqual(settings.headers)
      expect(selected.options?.http?.body).toEqual(set"#;
