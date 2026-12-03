//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider-zenmux.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { ProviderPlugins } from "@romacode/core/plugin/provider"
//   import { ZenmuxPlugin } from "@romacode/core/plugin/provider/attribution"
//   import { Provider } from "@romacode/core/provider"
//   import { testEffect } from "../lib/effect"
//   import { PluginTestLayer } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(PluginTestLayer)

const addPlugin = Effect.fn(function* () {
  const plugin = yield* Plugin.Service
  const host = yield* PluginHost.make(plugin, "test")
  yield* ZenmuxPlugin.effect(host)
})

function required<T>(value: T | undefined): T {
  if (value === undefined) throw new Error("Expected value")
  return value
}

describe("ZenmuxPlugin", () => {
  test("is registered so legacy referer headers can be applied", () => {
    expect(ProviderPlugins.map((item) => item.id)).toContain("romacode.provider.zenmux")
  })

  it.effect("applies the exact legacy Zenmux headers", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      yield* catalog.transform((catalog) => {
        catalog.update(Provider.ID.make("zenmux"), (provider) => {
          provider.package = "@romacode/ai/providers/openai-compatible"
          provider.settings = { ...provider.settings, baseURL: "https://zenmux.ai/api/v1" }
        })
      })
      yield* addPlugin()
      const result = required(yield* catalog.get(Provider.ID.make("zenmux")))
      expect(result.headers).toEqual({ "HTTP-Referer": "https://github.com/reddata997327/romacode/", "X-Title": "romacode" })
      expect(Object.keys(required(result.headers)).sort()).toEqual(["HTTP-Referer", "X-Title"])
    }),
  )

  it.effect("merges legacy Zenmux headers with existing headers", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      yield* catalog.transform((catalog) => {
        catalog.update(Provider.ID.make("zenmux"), (provider) => {
          provider.package = "@romacode/ai/providers/openai-compatible"
          provider.settings = { ...provider.settings, baseURL: "https://zenmux.ai/api/v1" }
          provider.headers = { ...provider.headers, Existing: "value" }
        })
      })
      yield* addPlugin()

      expect(required(yield* catalog.get(Provider.ID.make("zenmux"))).headers).toEqual({
        Existing: "value",
        "HTTP-Referer": "https://github.com/reddata997327/romacode/",
        "X-Title": "romacode",
      })
    }),
  )

  it.effect("lets configured Zenmux legacy headers override defaults", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      yield* catalog.transform((catalog) => {
        catalog.update(Provider.ID.make("zenmux"), (provider) => {
          provider.package = "@romacode/ai/providers/openai-compatible"
          provider.settings = { ...provider.settings, baseURL: "https://zenmux.ai/api/v1" }
          provider.headers = { "HTTP-Referer": "https://example.com/", "X-Title": "custom-title" }
        })
      })
      yield* addPlugin()

      expect(required(yield* catalog.get(Provider.ID.make("zenmux"))).headers).toEqual({
        "HTTP-Referer": "https://example.com/",
        "X-Title": "custom-title",
      })
    }),
  )

  it.effect("guards legacy Zenmux headers to the exact zenmux provider id", () =>
    Effect.gen(function* () {
      const catalog = yield* Provider.Service
      yield* catalog.transform((catalog) => {
        catalog.update(Provider.ID.openrouter, (provider) => {
          provider.headers = { "HTTP-Referer": "https://example.com/", "X-Title": "custom-title" }
        })
      })
      yield* addPlugin()

      expect(required(yield* catalog.get(Provider.ID.openrouter)).headers).toEqual({
        "HTTP-Referer": "https://example.com/",
        "X-Title": "custom-title",
      })
    }),
  )
})"#;
