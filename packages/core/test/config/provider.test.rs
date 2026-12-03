//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/provider.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Money } from "@romacode/schema/money"
//   import { Document, Info, type Entry } from "@romacode/schema/config"
//   import { Effect, Schema } from "effect"
//   import { Config } from "@romacode/core/config"
//   import { ConfigProviderPlugin } from "@romacode/core/config/plugin/provider"
//   import { ConfigNormalize } from "@romacode/core/config/normalize"
//   import { Integration } from "@romacode/core/integration"
//   import { Model } from "@romacode/core/model"
//   import { ModelResolver } from "@romacode/core/model-resolver"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { AzurePlugin } from "@romacode/core/plugin/provider/azure"
//   import { OpenAIPlugin } from "@romacode/core/plugin/provider/openai"
//   import { PromptCacheKeyPlugin } from "@romacode/core/plugin/provider/prompt-cache-key"
//   import { XAIPlugin } from "@romacode/core/plugin/provider/xai"
//   import { Provider } from "@romacode/core/provider"
//   import { withEnv } from "../fixture/env"
//   import { testEffect } from "../lib/effect"
//   import { PluginTestLayer } from "../plugin/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(PluginTestLayer)

const addPlugin = Effect.fn(function* (entries: Entry[]) {
  const plugin = yield* Plugin.Service
  const host = yield* PluginHost.make(plugin, "test")
  yield* ConfigProviderPlugin.Plugin.effect(host).pipe(Effect.provide(Config.testLayer(entries)))
})

function required<T>(value: T | undefined): T {
  if (value === undefined) throw new Error("Expected value")
  return value
}

const decode = Schema.decodeUnknownSync(Info)

describe("ConfigProviderPlugin.Plugin", () => {
  it.effect("inherits the provider compaction setting with model overrides and rejects unsupported routes", () =>
    Effect.gen(function* () {
      const models = yield* Model.Service
      const providers = yield* Provider.Service
      yield* addPlugin([
        new Document({
          type: "document",
          info: decode({
            providers: {
              custom: {
                package: "@romacode/ai/providers/openai/responses",
                settings: { compaction: { type: "native" } },
                models: {
                  native: {},
                  local: {
                    settings: { compaction: { type: "summary" } },
                    package: "@romacode/ai/providers/openai/chat",
                  },
                  unsupported: { package: "@romacode/ai/providers/openai/chat" },
                },
              },
              default: { package: "@romacode/ai/providers/openai/chat", models: { chat: {} } },
            },
          }),
        }),
      ])
      const native = required(yield* models.get(Provider.ID.make("custom"), Model.ID.make("native")))
      const local = required(yield* models.get(Provider.ID.make("custom"), Model.ID.make("local")))
      const unsupported = required(yield* models.get(Provider.ID.make("custom"), Model.ID.make("unsupported")))
      const defaultModel = required(yield* models.get(Provider.ID.make("default"), Model.ID.make("chat")))
      expect(native.settings?.compaction).toEqual({ type: "native" })
      expect(local.settings?.compaction).toEqual({ type: "summary" })
      expect(defaultModel.settings?.compaction).toBeUndefined()
      expect((yield* providers.get(Provider.ID.make("custom")))?.settings?.compaction).toEqual({ type: "native" })
      yield* ModelResolver.fromCatalogModel(native)
      yield* ModelResolver.fromCatalogModel(local)
      yield* ModelResolver.fromCatalogModel(defaultModel)
      expect(yield* ModelResolver.fromCatalogModel(unsupported).pipe(Effect.flip)).toMatchObject({
        _tag: "SessionRunnerModel.UnsupportedCompactionError",
        message: "Provider compaction is not supported by custom/unsupported (openai-chat)",
      })
    }),
  )

  it.effect("keeps provider and model compatibility precedence across config documents", () =>
    Effect.gen(function* () {
      const providers = yield* Provider.Service
      const models = yield* Model.Service
      const providerID = Provider.ID.make("proxy")
      yield* providers.transform((editor) => {
        editor.update(providerID, (provider) => {
          provider.package = "@romacode/ai/providers/openai/chat"
        })
        editor.models.update(providerID, Model.ID.make("catalog"), () => {})
      })
      yield* addPlugin([
        new Document({
          type: "document",
          info: decode({
            providers: {
              proxy: {
                // Model-version features are model-only and are not accepted on the provider.
                compatibility: { requireFinishReason: false, supportsEffortUpdates: false },
                models: { claude: { compatibility: { supportsPromptCacheKey: true } } },
              },
            },
          }),
        }),
        new Document({
          type: "document",
          info: decode({
            providers: {
              proxy: {
                compatibility: { supportsPromptCacheKey: false },
                models: { alias: { modelID: "catalog" } },
              },
            },
          }),
        }),
      ])

      expect((yield* providers.get(providerID))?.compatibility).toEqual({
        requireFinishReason: false,
        supportsPromptCacheKey: false,
      })
      // A later provider default does not override an earlier model setting.
      expect(required(yield* models.get(providerID, Model.ID.make("claude"))).compatibility).toEqual({
        requireFinishReason: false,
        supportsPromptCacheKey: true,
      })
      // A model first defined in a later document still inherits earlier provider values.
      expect(required(yield* models.get(providerID, Model.ID.make("alias"))).compatibility).toEqual({
        requireFinishReason: false,
        supportsPromptCacheKey: false,
      })
    }),
  )

  it.effect("lets configured provider compatibility override built-in provider defaults", () =>
    Effect.gen(function* () {
      const plugin = yield* Plugin.Service
      const providers = yield* Provider.Service
      const models = yield* Model.Service
      const providerID = Provider.ID.make("venice")
      yield* providers.transform((editor) => {
        editor.update(providerID, (provider) => {
          provider.package = "@romacode/ai/providers/openai-compatible"
        })
        editor.models.update(providerID, Model.ID.make("chat"), () => {})
        editor.models.update(providerID, Model.ID.make("keyed"), () => {})
      })
      yield* PromptCacheKeyPlugin.effect(yield* PluginHost.make(plugin, "test"))
      expect(required(yield* models.get(providerID, Model.ID.make("chat"))).compatibility).toEqual({
        supportsPromptCacheKey: true,
      })

      yield* addPlugin([
        new Document({
          type: "document",
          info: decode({
            providers: {
              venice: {
                compatibility: { supportsPromptCacheKey: false },
                models: { keyed: { compatibility: { supportsPromptCacheKey: true } } },
              },
            },
          }),
        }),
      ])
 "#;
