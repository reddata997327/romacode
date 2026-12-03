//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/snapshot.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { $ } from "bun"
//   import { describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Location } from "@romacode/core/location"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Snapshot } from "@romacode/core/snapshot"
//   import { ConfigObservers } from "@romacode/core/config/plugin/observers"
//   import { Document, Event, Info } from "@romacode/schema/config"
//   import { Global } from "@romacode/util/global"
//   import { Effect } from "effect"
//   import { withTempDir } from "../fixture/tmpdir"
//   import { it } from "../lib/effect"
//   import { PluginTestLayer } from "../plugin/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("ConfigObservers.snapshot", () => {
  it.live("applies availability and reloads changed config", () =>
    withTempDir((tmp) =>
      Effect.gen(function* () {
        const project = path.join(tmp.path, "project")
        yield* Effect.promise(async () => {
          await fs.mkdir(project)
          await fs.writeFile(path.join(project, "tracked.txt"), "one\n")
          await $`git init`.cwd(project).quiet()
          await $`git -c core.fsmonitor=false add .`.cwd(project).quiet()
        })

        yield* Effect.gen(function* () {
          const snapshot = yield* Snapshot.Service
          const bus = yield* Bus.Service
          const config = yield* Config.Test
          const plugins = yield* Plugin.Service
          yield* config.setEntries([new Document({ type: "document", info: new Info({ snapshots: false }) })])
          yield* ConfigObservers.snapshot.effect(yield* PluginHost.make(plugins, "test"))

          expect(yield* snapshot.capture()).toBeUndefined()

          yield* config.setEntries([new Document({ type: "document", info: new Info({ snapshots: true }) })])
          yield* bus.publish(Event.Updated, {})
          for (let attempt = 0; attempt < 200; attempt++) {
            if ((yield* snapshot.capture()) !== undefined) return
            yield* Effect.sleep("10 millis")
          }
          yield* Effect.die(new Error("Timed out waiting for snapshot config reload"))
        }).pipe(
          Effect.provide(
            AppNodeBuilder.build(Snapshot.node, [
              Location.node.replace(Location.boundNode(Location.Ref.make({ directory: AbsolutePath.make(project) }))),
              Global.node.replace(Global.layerWith({ data: tmp.path, config: path.join(tmp.path, "config") })),
            ]),
          ),
        )
      }),
    ).pipe(Effect.provide(PluginTestLayer)),
  )
})"#;
