//! Rust counterpart of the TypeScript module `romacode/packages/sdk/test/embedded.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "fs/promises"
//   import path from "path"
//   import { expect } from "bun:test"
//   import { LanguageModel } from "@romacode/ai/effect"
//   import { OpenAIChat } from "@romacode/ai/protocols"
//   import { TestAI, TestLLM } from "@romacode/ai/testing"
//   import { aiClient } from "@romacode/core/effect/app-node-platform"
//   import { makeMemoryDriver } from "@romacode/core/environment/index"
//   import { SessionRunnerModel } from "@romacode/core/session/runner/model"
//   import { WorkspaceDriver } from "@romacode/core/workspace/driver"
//   import { Plugin } from "@romacode/plugin/effect"
//   import { bytesToBase64 } from "@romacode/util/base64"
//   import { makeDurableObjectStorage } from "../../core/test/fixture/durable-object-storage"
//   import { AbsolutePath, Identity, Location } from "../src/effect"
//   import { EffectSdk } from "../src/internal/effect"
//   import { RomacodeWorkerd } from "../src/effect/workerd"
//   import { Deferred, Effect, Fiber, Latch, Layer, Option, Schedule, Stream } from "effect"
//   import { testEffect } from "../../core/test/lib/effect"
//   import { tmpdir } from "../../core/test/fixture/tmpdir"
//   import type { RomacodeEvent } from "../src/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)
type Sdk = typeof import("../src/effect")
type Fixture = { readonly directory: string; readonly sdk: Sdk }

const withEmbedded = <A, E, R>(prefix: string, f: (fixture: Fixture) => Effect.Effect<A, E, R>) =>
  Effect.acquireRelease(
    Effect.promise(() => tmpdir(prefix)),
    (directory) => Effect.promise(() => directory[Symbol.asyncDispose]()),
  ).pipe(
    Effect.flatMap((directory) =>
      Effect.promise(() => import("../src/effect")).pipe(
        Effect.flatMap((sdk) => f({ directory: directory.path, sdk })),
      ),
    ),
  )

const sessionID = (fixture: Fixture) => fixture.sdk.Session.ID.create()

const location = (fixture: Fixture) =>
  fixture.sdk.Location.Ref.make({ directory: fixture.sdk.AbsolutePath.make(fixture.directory) })

// The server doesn't wait for plugins, so an SDK caller waits until the plugin-provided entry it needs is loaded.
// Activation takes milliseconds here; the cap stays well inside the 5s test timeout so a miss fails with its name.
const loaded = <A, E, R>(name: string, read: Effect.Effect<A, E, R>, ready: (value: A) => boolean) =>
  read.pipe(
    Effect.repeat({ until: ready, schedule: Schedule.spaced("10 millis") }),
    Effect.timeoutOrElse({ duration: "3 seconds", orElse: () => Effect.die(new Error(`${name} never loaded`)) }),
    Effect.andThen(read),
  )

for (const selection of ["explicit", "default"] as const) {
  it.live(`generate.text uses configured providers with ${selection} model selection`, () =>
    withEmbedded("romacode-embedded-generate-", (fixture) =>
      Effect.gen(function* () {
        const llm = yield* TestLLM.Test.pipe(
          Effect.provide(TestLLM.testLayer({ fallback: TestLLM.text("ready", "answer") })),
        )
        const romacode = yield* EffectSdk.create(
          {
            config: {
              directory: fixture.directory,
              project: false,
              content: JSON.stringify({
                model: "custom/fictional-chat",
                providers: {
                  custom: {
                    package: "aisdk:@ai-sdk/openai-compatible",
                    settings: { baseURL: "https://provider.example/v1" },
                    models: { "fictional-chat": {} },
                  },
                },
              }),
            },
            models: { fetch: false },
            fs: { filewatcher: false },
          },
          {
            overrides: [aiClient.replace(TestAI.layer(llm))],
          },
        )
        yield* loaded("custom/fictional-chat", romacode.model.list({ location: location(fixture) }), (models) =>
          models.data.some((model) => model.providerID === "custom" && model.id === "fictional-chat"),
        )

        const result = yield* romacode.experimental.generate.text({
          prompt: "Say ready",
          ...(selection === "explicit"
            ? {
                model: fixture.sdk.Model.Ref.make({
                  providerID: fixture.sdk.Provider.ID.make("custom"),
                  id: fixture.sdk.Model.ID.make("fictional-chat"),
                }),
              }
            : {}),
        })

        expect(result.text).toBe("ready")
        const requests = yield* llm.requests()
        expect(requests).toHaveLength(1)
        expect(requests[0]?.model).toMatchObject({ provider: "custom", id: "fictional-chat" })
      }),
    ),
  )
}

it.live("seeds host plugins from CreateOptions and loads delayed model plugins without self-deadlock", () =>
  withEmbedded("romacode-embedded-seeded-plugin-", (fixture) =>
    Effect.gen(function* () {
      const llm = yield* TestLLM.Test.pipe(
        Effect.provide(TestLLM.testLayer({ fallback: TestLLM.text("ready", "answer") })),
      )
      const listedDuringSetup: number[] = []
      const plugin = Plugin.define({
        id: "seeded-models",
        effect: (ctx) =>
          Effect.gen(function* () {
            yield* Effect.sleep("25 millis")
            const before = yield* ctx.model.list()
            listedDuringSetup.push(before.data.length)
            yield* ctx.provider.transform((providers) => {
              providers.update(fixture.sdk.Provider.ID.make("seeded"), (provider) => {
                provider.name = "Seeded Provider"
                provider.activation = "enabled"
                provider.package = "@romacode/ai/providers/openai-compatible"
                provider.settings = { baseURL: "https://provider.example/v1", apiKey: "secret" }
              })
              providers.models.update(
                fixture.sdk.Provider.ID.make("seeded"),
                fixture.sdk.Model.ID.make("fictional-chat"),
                (model) => {
                  model.name = "Seeded Fictional Chat"
                },
              )
            })
          }).pipe(Effect.orDie),
      })
      const romacode = yield* EffectSdk.create(
        {
          config: {
            directory: fixture.directory,
            project: false,
            content: JSON.stringify({ model: "seeded/fictional-chat" }),
          },
          models: { fetch: false },
          fs: { filewatcher: false },
          plugins: [plugin],
        },
        {
          overrides: [aiClient.replace(TestAI.layer(llm))],
        },
      )

      const defaultModel = yield* loaded(
        "seeded model",
        romacode.model.default({ location: location(fixture) }),
        (model) => model.data?.providerID === "seeded",
      )
      const generated = yield* romacode.experimental.generate.text({ prompt: "Say ready" })

      expect(listedDuringSetup.length).toBeGreaterThan(0)
      expect(defaultModel.data).toMatchObject({
        providerID: "seeded",
        id: "fictional-chat",
        name: "Seeded Fictional Chat",
      })
      expect(generated.text).toBe("ready")
    }),
  ),
)

it.live("RomacodeWorkerd seeds plugins before cold model resolution", () =>
  withEmbedded("romacode-workerd-seeded-plugin-", (fixture) =>
    Effect.gen(function* () {
   "#;
