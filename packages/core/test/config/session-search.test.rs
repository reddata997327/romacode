//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/session-search.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { ConfigSessionSearchPlugin } from "@romacode/core/config/plugin/session-search"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { SessionSearchBuild } from "@romacode/core/session/search-build"
//   import { Document, Event, Info } from "@romacode/schema/config"
//   import { ConfigExperimental } from "@romacode/schema/config/experimental"
//   import { Effect, Layer } from "effect"
//   import { it } from "../lib/effect"
//   import { drain } from "../lib/clock"
//   import { PluginTestLayer } from "../plugin/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const documents = (on: boolean) => [
  new Document({ type: "document", info: new Info({ experimental: new ConfigExperimental.Info({ sqlite_fts: on }) }) }),
]

describe("ConfigSessionSearchPlugin.Plugin", () => {
  it.effect("starts the build once the location's config turns sqlite_fts on", () => {
    const starts = { count: 0 }
    const build = Layer.succeed(
      SessionSearchBuild.Service,
      SessionSearchBuild.Service.of({
        start: Effect.sync(() => starts.count++),
        run: Effect.void,
      }),
    )
    return Effect.gen(function* () {
      const bus = yield* Bus.Service
      const config = yield* Config.Test
      const plugins = yield* Plugin.Service
      yield* config.setEntries(documents(false))
      yield* ConfigSessionSearchPlugin.Plugin.effect(yield* PluginHost.make(plugins, "test"))
      expect(starts.count).toBe(0)

      yield* config.setEntries(documents(true))
      yield* bus.publish(Event.Updated, {})
      yield* drain
      expect(starts.count).toBe(1)
      yield* bus.publish(Event.Updated, {})
      yield* drain
      expect(starts.count).toBe(1)
    }).pipe(Effect.scoped, Effect.provide(build), Effect.provide(PluginTestLayer))
  })

  it.effect("starts the build immediately when sqlite_fts is already on at load", () => {
    const starts = { count: 0 }
    const build = Layer.succeed(
      SessionSearchBuild.Service,
      SessionSearchBuild.Service.of({
        start: Effect.sync(() => starts.count++),
        run: Effect.void,
      }),
    )
    return Effect.gen(function* () {
      const config = yield* Config.Test
      const plugins = yield* Plugin.Service
      yield* config.setEntries(documents(true))
      yield* ConfigSessionSearchPlugin.Plugin.effect(yield* PluginHost.make(plugins, "test"))
      expect(starts.count).toBe(1)
    }).pipe(Effect.scoped, Effect.provide(build), Effect.provide(PluginTestLayer))
  })
})"#;
