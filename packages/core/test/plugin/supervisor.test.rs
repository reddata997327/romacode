//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/supervisor.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Clock, Deferred, Duration, Effect, Layer, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import type { LanguageModelV3 } from "@ai-sdk/provider"
//   import { define } from "@romacode/plugin/effect/plugin"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Npm } from "@romacode/util/npm"
//   import { AISDK } from "@romacode/core/aisdk"
//   import { Command } from "@romacode/core/command"
//   import { ConfigPluginSource } from "@romacode/core/config/plugin/source"
//   import { Instance } from "@romacode/core/instance"
//   import { LocationServiceMap } from "@romacode/core/location-services"
//   import { Location } from "@romacode/core/location"
//   import { Model } from "@romacode/core/model"
//   import { Plugin } from "@romacode/core/plugin"
//   import { Provider } from "@romacode/core/provider"
//   import { SdkPlugins } from "@romacode/core/plugin/sdk"
//   import { PluginUpdate } from "@romacode/core/plugin/update"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Database } from "../../src/database/database"
//   import { Bus } from "../../src/bus"
//   import { tempGlobalLayer } from "../fixture/global"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const id = Plugin.ID.make("account-prompts")

// Host and instance plugins share one ID; each registers a distinct command so the winner is observable.
const greeter = (command: string, plugin: string = id) =>
  define({
    id: plugin,
    effect: (ctx) =>
      ctx.command.transform((editor) => editor.add({ name: command, execute: () => Effect.void })).pipe(Effect.asVoid),
  })

// Every supervisor activation scans the config plugin operations once, so counting scans counts activations.
const source: { activations: number; operations: ConfigPluginSource.Operation[] } = { activations: 0, operations: [] }
const sourceLayer = Layer.succeed(
  ConfigPluginSource.Service,
  ConfigPluginSource.Service.of({
    operations: () =>
      Effect.sync(() => {
        source.activations++
        return source.operations
      }),
    changes: () => Stream.never,
  }),
)

// Package checks report `available` after `delay`, and packages in `stays` don't follow updates; updates are recorded
// instead of installed.
const packages = { available: false, delay: Duration.zero, checks: 0, stays: [] as string[], updated: [] as string[] }

const instances = Layer.effect(
  LocationServiceMap.Service,
  Effect.gen(function* () {
    const map = yield* makeLocationServiceMap(
      (ref: Location.Ref) =>
        Instance.layer(ref, { discovery: false, plugins: [greeter("instance-greet")], replacements: bindings }),
      { idleTimeToLive: Duration.infinity },
    )
    const bindings: LayerNode.Replacements = [
      Global.node.replace(tempGlobalLayer),
      offlineModels,
      ConfigPluginSource.node.replace(sourceLayer),
      Npm.node.replace(
        Layer.succeed(
          Npm.Service,
          Npm.Service.of({
            add: (pkg) =>
              Effect.fail(
                new Npm.InstallFailedError({
                  add: [pkg],
                  dir: "",
                  cause: new Error(`Unexpected Npm.add(${pkg})`),
                }),
              ),
            resolve: (name) => Effect.succeed({ directory: "", name }),
            check: () =>
              Effect.sleep(packages.delay).pipe(
                Effect.andThen(Effect.sync(() => packages.checks++)),
                Effect.as(packages.available),
              ),
            update: (pkg) =>
              packages.available
                ? Effect.sync(() => {
                    packages.updated.push(pkg)
                    return { directory: "", name: pkg }
                  })
                : Effect.fail(
                    new Npm.InstallFailedError({
                      add: [pkg],
                      dir: "",
                      cause: new Error(`Unexpected Npm.update(${pkg})`),
                    }),
                  ),
            follows: (pkg) => Effect.succeed(!packages.stays.includes(pkg)),
            reject: () => Effect.succeed(false),
            which: () => Effect.undefined,
          }),
        ),
      ),
      LocationServiceMap.node.replace(Layer.succeed(LocationServiceMap.Service, map)),
      Instance.node.replace(
        Layer.succeed(Instance.Service, {
          provide: (session) => Effect.provide(map.get(session.location)),
        }),
      ),
    ]
    return map
  }),
)

const it = testEffect(
  AppNodeBuilder.build(LayerNode.group([Database.node, Bus.node, SdkPlugins.node, LocationServiceMap.node]), [
    Global.node.replace(tempGlobalLayer),
    offlineModels,
    LocationServiceMap.node.replace(instances),
  ]),
)

describe("PluginSupervisor", () => {
  it.live("reports a duplicate plugin ID as a failure without dropping the generation", () =>
    Effect.gen(function* () {
      const sdk = yield* SdkPlugins.Service
      yield* sdk.register(greeter("host-greet"))
      const directory = yield* tmpdirScoped()
      const locations = yield* LocationServiceMap.Service
      const state = yield* Effect.gen(function* () {
        const plugins = yield* Plugin.Service
        yield* plugins.awaitActivation
        const commands = yield* Command.Service
        return {
          inventory: yield* plugins.list(),
          host: yield* commands.get("host-greet"),
          instance: yield* commands.get("instance-greet"),
        }
      }).pipe(
        Effect.scoped,
        Effect.provide(locations.get(Location.Ref.make({ directory: AbsolutePath.make(directory.path) }))),
      )

      // Earlier boot order wins: the host SDK plugin activates and the instance copy is reported.
      expect(state.inventory.filter((plugin) => plugin.id === id)).toEqual([
        { id, source: { type: "sdk" }, state: { status: "active" }, features: { server: true } },
        {
          id,
          source: { type: "sdk" },
          state: { status: "failed", error: `Duplicate plugin ID: ${id}` },
          features: { server: true },
        },
      ])
      expect(state.host).toBeDefined()
      expect(state.instance).toBeUndefined()
      // Builtins stay active: the duplicate is a plugin failure, not a generation defect.
      expect(
        state.inventory.some((plugin) => plugin.id?.startsWith("romacode.") && plugin.state.status === "active"),
      ).toBe(true)
    }),
  )

  it.effect("activates the initial generation without waiting for the reload debounce", () =>
    Effect.gen(function* () {
      source.activations = 0
      const directory = yield* tmpdirScoped()
      const locations = yield* LocationServiceMap.Service
      yield* Effect.gen(function* () {
        const plugins = yield* Plugin.Service
        const commands = yield* Command.Service
        // The TestClock never advances here, so any timer between boot and the first activation would hang this.
        yield* plugins.awaitActivation
        expect(yield* commands.get("instance-greet")).toBeDefined()
      }).pipe(
        Effect.scoped,
        Effect.provide(locations.get(Location.Ref.make({ directory: AbsolutePath.make(directory.path) }))),
      )
      expect(source.activations).toBe(1)
    }),
  )

  it.e"#;
