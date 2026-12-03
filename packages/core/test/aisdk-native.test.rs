//! Rust counterpart of the TypeScript module `romacode/packages/core/test/aisdk-native.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { AISDKNative } from "@romacode/core/aisdk-native"
//   import { Provider } from "@romacode/core/provider"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function map(
  packageName: string,
  settings: Readonly<Record<string, unknown>>,
  modelID = "test-model",
  providerID = "test-provider",
) {
  const target: {
    package?: string
    settings?: Record<string, unknown>
    headers?: Record<string, string>
    body?: Record<string, unknown>
  } = {
    package: `aisdk:${packageName}`,
    settings: { ...settings },
  }
  AISDKNative.rewrite(target, { builtins: Provider.builtinPackages, specifier: target.package, providerID, modelID })
  return target.package?.startsWith("aisdk:") ? undefined : target
}

describe("AISDKNative", () => {
  test.each([
    { specifier: "aisdk:constructor", providerID: "test-provider" },
    { specifier: "aisdk:toString", providerID: "test-provider" },
    { specifier: "aisdk:__proto__", providerID: "test-provider" },
    { specifier: "constructor", providerID: "test-provider" },
    { specifier: "aisdk:toString", providerID: "cloudflare-ai-gateway" },
    { specifier: "toString", providerID: "cloudflare-ai-gateway" },
    { specifier: "aisdk:name", providerID: "constructor" },
    { specifier: "name", providerID: "constructor" },
    { specifier: "aisdk:@ai-sdk/openai", providerID: "toString", expected: "@romacode/ai/providers/openai" },
    {
      specifier: "aisdk:@ai-sdk/openai",
      providerID: "cloudflare-ai-gateway",
      expected: "@romacode/ai/providers/cloudflare-ai-gateway",
    },
    {
      specifier: "@romacode/ai/providers/google-vertex-chat",
      providerID: "test-provider",
      expected: "@romacode/ai/providers/google-vertex/chat",
    },
  ])(
    "parses $specifier for $providerID without inherited package lookups",
    ({ specifier, providerID, expected = specifier }) => {
      const target: { package?: string; settings: Record<string, unknown> } = { package: specifier, settings: {} }
      AISDKNative.rewrite(target, { builtins: Provider.builtinPackages, specifier, providerID, modelID: "test-model" })
      expect(target.package).toBe(expected)
      if (AISDKNative.isAISDK(specifier)) {
        expect(AISDKNative.native(AISDKNative.packageName(specifier), { providerID })).toBe(
          expected === specifier ? undefined : expected,
        )
      }
    },
  )

  test("keeps Cloudflare AI Gateway models on its native gateway package", () => {
    for (const packageName of [
      "ai-gateway-provider",
      "@ai-sdk/openai",
      "@ai-sdk/anthropic",
      "@ai-sdk/openai-compatible",
    ]) {
      expect(map(packageName, {}, "openai/gpt-5.4", "cloudflare-ai-gateway")?.package).toBe(
        "@romacode/ai/providers/cloudflare-ai-gateway",
      )
    }
  })

  test("maps Vercel AI Gateway packages to native routes", () => {
    expect(
      map(
        "@ai-sdk/gateway",
        {
          apiKey: "secret",
          headers: { "x-gateway": "test" },
          extraBody: { custom: true },
          gateway: { order: ["anthropic"] },
          reasoningEffort: "high",
        },
        "anthropic/claude-sonnet-5.5",
        "vercel",
      ),
    ).toEqual({
      package: "@romacode/ai/providers/vercel-ai-gateway",
      settings: {
        apiKey: "secret",
        gateway: { order: ["anthropic"] },
        reasoningEffort: "high",
      },
      headers: { "x-gateway": "test" },
      body: { custom: true },
    })
  })

  test("maps OpenAI-family packages and request options to native providers", () => {
    expect(
      map("@ai-sdk/openai", {
        apiKey: "secret",
        baseURL: "https://api.meta.ai/v1",
        organization: "org",
        reasoningEffort: "xhigh",
        reasoningSummary: "auto",
        include: ["reasoning.encrypted_content"],
        truncation: "auto",
      }),
    ).toEqual({
      package: "@romacode/ai/providers/openai",
      settings: {
        apiKey: "secret",
        baseURL: "https://api.meta.ai/v1",
        reasoningEffort: "xhigh",
        reasoningSummary: "auto",
        include: ["reasoning.encrypted_content"],
        truncation: "auto",
        organization: "org",
      },
    })
    expect(map("@ai-sdk/openai-compatible", { baseURL: "https://example.com/v1", reasoningEffort: "high" })).toEqual({
      package: "@romacode/ai/providers/openai-compatible",
      settings: {
        baseURL: "https://example.com/v1",
        provider: "test-provider",
        reasoningEffort: "high",
      },
    })
  })

  test("maps Anthropic settings and request options to the native provider", () => {
    expect(
      map("@ai-sdk/anthropic", {
        authToken: "token",
        baseURL: "https://anthropic.example/v1",
        thinking: { type: "adaptive", display: "summarized" },
        effort: "high",
      }),
    ).toEqual({
      package: "@romacode/ai/providers/anthropic",
      settings: {
        authToken: "token",
        baseURL: "https://anthropic.example/v1",
        thinking: { type: "adaptive", display: "summarized" },
        effort: "high",
      },
    })
  })

  test("maps Cerebras, DeepInfra, Groq, and Together AI settings, headers, and reasoning options to native providers", () => {
    for (const name of ["cerebras", "deepinfra", "groq", "togetherai"]) {
      expect(
        map(`@ai-sdk/${name}`, {
          apiKey: "secret",
          baseURL: `https://${name}.example/v1`,
          headers: { "x-provider": name },
          reasoningEffort: "high",
          customOption: { enabled: true },
        }),
      ).toEqual({
        package: `@romacode/ai/providers/${name}`,
        settings: {
          apiKey: "secret",
          baseURL: `https://${name}.example/v1`,
          reasoningEffort: "high",
          customOption: { enabled: true },
        },
        headers: { "x-provider": name },
      })
      expect(map(`@ai-sdk/${name}`, {})).toEqual({
        package: `@romacode/ai/providers/${name}`,
        settings: {},
      })
    }
  })

  test("maps supported Mistral settings and request overlays to the native provider", () => {
    expect(
      map("@ai-sdk/mistral", {
        apiKey: "secr"#;
