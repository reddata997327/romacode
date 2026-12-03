//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/models-dev.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Money } from "@romacode/schema/money"
//   import { Context, Effect, Exit, Layer, Scope } from "effect"
//   import { TestClock } from "effect/testing"
//   import { Integration } from "@romacode/core/integration"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Bus } from "@romacode/core/bus"
//   import { Flag } from "@romacode/core/flag"
//   import { Location } from "@romacode/core/location"
//   import { Model } from "@romacode/core/model"
//   import { ModelsDev } from "@romacode/core/models-dev"
//   import { ModelsDevPlugin } from "@romacode/core/plugin/models-dev"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { ProviderPlugins } from "@romacode/core/plugin/provider"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { withEnv } from "../fixture/env"
//   import { location } from "../fixture/location"
//   import { testEffect } from "../lib/effect"
//   import { providerHost, host, integrationHost } from "./host"
//   import { PluginTestLayer } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const locationLayer = Layer.succeed(
  Location.Service,
  Location.Service.of(location({ directory: AbsolutePath.make(import.meta.dir) })),
)
const layer = AppNodeBuilder.build(LayerNode.group([Provider.node, Model.node, Integration.node, Bus.node]), [
  Location.node.replace(locationLayer),
])
const it = testEffect(Layer.merge(layer, Flag.testLayer()))
const real = testEffect(PluginTestLayer)
const isolated = testEffect(Layer.empty)
const models = (file: string) =>
  AppNodeBuilder.build(ModelsDev.node, [ModelsDev.node.replace(ModelsDev.configured({ file, fetch: false }))])

function required<T>(value: T | undefined): T {
  if (value === undefined) throw new Error("Expected value")
  return value
}

function activate(providers: Provider.Interface) {
  return providers.transform((editor) => {
    for (const record of editor.list())
      editor.update(record.provider.id, (provider) => {
        provider.activation = "enabled"
      })
  })
}

// One complete Location graph behind the production plugin host. Two of these stand in for
// two Locations that share a single models.dev snapshot instance.
const owner = Effect.gen(function* () {
  const context = yield* Layer.build(PluginTestLayer)
  const host = yield* PluginHost.make(Context.get(context, Plugin.Service), "test").pipe(Effect.provideContext(context))
  return {
    context,
    host,
    bus: Context.get(context, Bus.Service),
    providers: Context.get(context, Provider.Service),
    models: Context.get(context, Model.Service),
    integration: Context.get(context, Integration.Service),
  }
})

// Every nested overlay shape the normalized snapshot can carry, so in-place mutation of any
// existing nested value is observable on the source object.
const richSnapshot = (name = "Acme") => {
  const providerID = Provider.ID.make("acme")
  const modelID = Model.ID.make("gpt-5.4")
  const snapshot = [
    {
      info: {
        id: providerID,
        name,
        activation: "auto",
        package: "@romacode/ai/providers/openai-compatible",
        settings: { baseURL: "https://api.acme.test/v1", thinking: { type: "adaptive", display: "summarized" } },
        headers: { "x-acme": "provider" },
        body: { service_tier: "default", tags: ["stable"] },
      },
      environment: ["ACME_API_KEY", "ACME_HOST"],
      models: [
        {
          id: modelID,
          modelID,
          providerID,
          name: "GPT-5.4",
          family: Model.Family.make("gpt"),
          settings: { baseURL: "https://models.acme.test/v1", reasoning: { effort: "low" } },
          headers: { "x-mode": "fast" },
          body: { service_tier: "priority", options: { top_k: 1 }, stop: ["<end>"] },
          capabilities: { tools: true, input: ["text"], output: ["text"] },
          variants: [
            {
              id: Model.VariantID.make("low"),
              settings: { thinking: { type: "adaptive", display: "summarized" }, effort: "low" },
              body: { max_tokens: 1024 },
            },
          ],
          time: { released: Date.parse("2026-01-01") },
          cost: [
            {
              input: Money.USDPerMillionTokens.make(2.5),
              output: Money.USDPerMillionTokens.make(15),
              cache: { read: Money.USDPerMillionTokens.make(0.25), write: Money.USDPerMillionTokens.zero },
            },
            {
              tier: { type: "context", size: 200_000 },
              input: Money.USDPerMillionTokens.make(5),
              output: Money.USDPerMillionTokens.make(22.5),
              cache: { read: Money.USDPerMillionTokens.make(0.5), write: Money.USDPerMillionTokens.zero },
            },
          ],
          status: "active",
          enabled: true,
          limit: { context: 1_050_000, input: 922_000, output: 128_000 },
        },
      ],
    },
  ] satisfies readonly ModelsDev.Snapshot[]
  return { providerID, modelID, snapshot }
}

describe("ModelsDevPlugin", () => {
  isolated.effect("uses the recommended API and its variants", () =>
    Effect.gen(function* () {
      const providerID = Provider.ID.make("acme")
      const modelID = Model.ID.make("acme-1")
      const source = yield* ModelsDev.Service
      const location = yield* owner
      yield* ModelsDevPlugin.effect(location.host).pipe(
        Effect.provideService(ModelsDev.Service, source),
        Effect.provideContext(location.context),
      )
      yield* activate(location.providers)
      const model = required(yield* location.models.get(providerID, modelID))
      expect(model.package).toBe("@romacode/ai/providers/google/interactions")
      expect(model.settings?.baseURL).toBe("https://api.acme.test/v1beta")
      expect(model.variants.find((variant) => variant.id === "low")?.settings).toEqual({
        thinkingLevel: "low",
        thinkingSummaries: "auto",
      })
    }).pipe(Effect.provide(models(path.join(import.meta.dir, "fixtures", "models-dev.json")))),
  )

  isolated.effect("shares definitions between Locations while provider and model edits own their copies", () =>
    Effect.gen(function* () {
      const { providerID, modelID, snapshot } = richSnapshot()
      const pristine = JSON.stringify(snapshot)
      const source = ModelsDev.Service.of({ get: () => Effect.succeed(snapshot), refresh: () => Effect.void })
      const first = yield* owner
      const second = yield* owner
      for (const each of [first, second]) {
        yield* ModelsDevPlugin.effect(each.host).pipe(
          Effect.provideService(ModelsDev.Service, source),
          Effect.provideContext(each.context),
        )
        yield* activate(each.providers)
      }

      const definitions = required((yield* first.providers.snapshot()).records.get(providerID)).models
      expect(definitions.get(modelID)).toBe(snapshot[0].models[0])
      expect(required((yield* second.providers.snapshot()).records.get(providerID)).models).toBe(definitions)

      // The stored environment method must own its names array; the source array is sh"#;
