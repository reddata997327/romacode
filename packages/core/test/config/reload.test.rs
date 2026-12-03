//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/reload.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "path"
//   import fs from "fs/promises"
//   import { writeFileSync } from "node:fs"
//   import { describe, expect } from "bun:test"
//   import { Document, Event, Info } from "@romacode/schema/config"
//   import { Agent } from "@romacode/core/agent"
//   import { Command } from "@romacode/core/command"
//   import { Config } from "@romacode/core/config"
//   import { ConfigAgentPlugin } from "@romacode/core/config/plugin/agent"
//   import { ConfigCommandPlugin } from "@romacode/core/config/plugin/command"
//   import { ConfigPolicyPlugin } from "@romacode/core/config/plugin/policy"
//   import { ConfigProviderPlugin } from "@romacode/core/config/plugin/provider"
//   import { ConfigReferencePlugin } from "@romacode/core/config/plugin/reference"
//   import { ConfigSkillPlugin } from "@romacode/core/config/plugin/skill"
//   import { ConfigObservers } from "@romacode/core/config/plugin/observers"
//   import { Bus } from "@romacode/core/bus"
//   import { Integration } from "@romacode/core/integration"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Provider } from "@romacode/core/provider"
//   import { Reference } from "@romacode/core/reference"
//   import { Skill } from "@romacode/core/skill"
//   import { State } from "@romacode/core/state"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(
  Layer.merge(
    PluginTestLayer,
    AppNodeBuilder.build(LayerNode.group([AppProcess.node, ShellSelect.node, Job.node, SubagentJob.node])),
  ),
)
const decode = Schema.decodeUnknownSync(Info)
const document = path.join(import.meta.dir, "romacode.json")

describe("config plugin reloads", () => {
  for (const input of [
    { root: ".agents", global: false },
    { root: "home/.claude", global: true },
  ]) {
    it.live(`loads skills when ${input.root} appears after startup`, () =>
      Effect.acquireDisposable(Effect.promise(() => tmpdir())).pipe(
        Effect.flatMap((tmp) =>
          Effect.gen(function* () {
            const project = path.join(tmp.path, "project")
            const root = path.resolve(project, input.root)
            const file = path.join(project, "romacode.json")
            yield* Effect.promise(async () => {
              await fs.mkdir(path.join(project, "home"), { recursive: true })
              await fs.mkdir(path.join(project, "global"))
              await Bun.write(file, JSON.stringify({ shell: "initial" }))
            })
            return yield* Effect.gen(function* () {
              const config = yield* Config.Service
              const plugins = yield* Plugin.Service
              const skills = yield* Skill.Service
              const host = yield* PluginHost.make(plugins, "test")
              yield* ConfigSkillPlugin.CompatibilityPlugin.effect(host)
              expect(yield* skills.list()).toEqual([])

              // Finish startup by observing an ordinary config reload before creating the root.
              yield* Effect.promise(() => Bun.write(file, JSON.stringify({ shell: "ready" })))
              yield* waitUntil(
                config.entries().pipe(Effect.map((entries) => Config.latest(entries, "shell") === "ready")),
              )
              const skill = path.join(root, "skills", "probe", "SKILL.md")
              yield* Effect.promise(() =>
                Bun.write(skill, "---\nname: probe\ndescription: Hot reload\n---\nTest skill"),
              )
              yield* waitUntil(skills.list().pipe(Effect.map((items) => items.some((item) => item.id === "probe"))))
              expect((yield* skills.list())[0]?.path).toBe(AbsolutePath.make(skill))
              yield* Effect.promise(() => fs.rm(root, { recursive: true }))
              yield* waitUntil(skills.list().pipe(Effect.map((items) => items.length === 0)))
              yield* Effect.promise(() => Bun.write(skill, "---\nname: probe\ndescription: Recreated\n---\nTest skill"))
              yield* waitUntil(skills.list().pipe(Effect.map((items) => items[0]?.description === "Recreated")))
            }).pipe(Effect.provide(liveConfig(project, undefined, { global: input.global })))
          }),
        ),
      ),
    )
  }

  it.live("retains readiness signalled synchronously during initial config startup", () =>
    Effect.acquireDisposable(Effect.promise(() => tmpdir())).pipe(
      Effect.flatMap((tmp) => {
        const native = Watcher.Native.of({
          subscribe: (input) =>
            Effect.sync(() => {
              if (input.type === "entries" && input.target === tmp.path) {
                // No event is emitted: only synchronous readiness can trigger the reload.
                writeFileSync(path.join(tmp.path, "romacode.json"), JSON.stringify({ references: { docs: "./docs" } }))
              }
              return { unsubscribe: () => Promise.resolve() }
            }),
        })
        return Effect.gen(function* () {
          const plugins = yield* Plugin.Service
          const references = yield* Reference.Service
          const host = yield* PluginHost.make(plugins, "test")
          yield* ConfigReferencePlugin.Plugin.effect(host)
          yield* waitUntil(references.list().pipe(Effect.map((items) => items.some((item) => item.name === "docs"))))
          expect((yield* references.list())[0]?.path).toBe(AbsolutePath.make(path.join(tmp.path, "docs")))
        }).pipe(Effect.provide(liveConfig(tmp.path, native)))
      }),
    ),
  )

  it.live("loads the first config written while a new directory watch is starting", () =>
    Effect.acquireDisposable(Effect.promise(() => tmpdir())).pipe(
      Effect.flatMap((tmp) =>
        Effect.gen(function* () {
          const root = path.join(tmp.path, ".romacode")
          const parent = yield* Deferred.make<(update: Watcher.Update) => void>()
          const starting = yield* Deferred.make<void>()
          const release = yield* Deferred.make<void>()
          const native = Watcher.Native.of({
            subscribe: (input) =>
              Effect.gen(function* () {
                if (input.type === "entries" && input.target === tmp.path) {
                  yield* Deferred.succeed(parent, input.publish)
                }
                if (input.type === "directory" && input.target === root) {
                  yield* Deferred.succeed(starting, undefined)
                  yield* Deferred.await(release)
                }
                return { unsubscribe: () => Promise.resolve() }
              }),
          })
          return yield* Effect.gen(function* () {
            const plugins = yield* Plugin.Service
            const references = yield* Reference.Service
            const host = yield* PluginHost.make(plugins, "test")
            yield* ConfigReferencePlugin.Plugin.effect(host)
            const publish = yield* Deferred.await(parent)
            yield* Effect.promise(() => fs.mkdir(root))
            publish({ path: root, type: "create" })
            yield* Deferred.await(starting).pipe(Effect.timeout("2 seconds"))
            // No file event: the recursive native watch has not been acquired yet.
            yield* Effect.promise(() =>
              fs.writeFile(path.join(root, "romacode.json"), JSON.stringify({ references: { docs: "./docs" } })),
            )
            yield* Deferred.succeed(release, undefined)
            yield* waitUntil"#;
