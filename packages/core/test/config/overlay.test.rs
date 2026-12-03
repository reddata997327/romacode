//! Rust counterpart of the TypeScript module `romacode/packages/core/test/config/overlay.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, describe, expect } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { Duration, Effect, Layer, Schedule, Stream } from "effect"
//   import { Agent } from "@romacode/core/agent"
//   import { App } from "@romacode/core/app"
//   import { Config } from "@romacode/core/config"
//   import { ConfigPluginSource } from "@romacode/core/config/plugin/source"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Instance } from "@romacode/core/instance"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-services"
//   import { Plugin } from "@romacode/core/plugin"
//   import { SdkPlugins } from "@romacode/core/plugin/sdk"
//   import { Project } from "@romacode/core/project"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Skill } from "@romacode/core/skill"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Npm } from "@romacode/util/npm"
//   import { Bus } from "../../src/bus"
//   import { Database } from "../../src/database/database"
//   import { offlineModels } from "../fixture/models"
//   import { tmpdir, tmpdirScoped } from "../fixture/tmpdir"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const temp = await tmpdir()
afterAll(() => temp[Symbol.asyncDispose]())
// A release channel keeps project_overlay off by default, so global config turns it on for every test here.
await fs.mkdir(path.join(temp.path, "config"), { recursive: true })
await fs.writeFile(
  path.join(temp.path, "config", "romacode.json"),
  JSON.stringify({ experimental: { project_overlay: true } }),
)
// One Global for the app and every instance, so the test writes where the instances read.
const globalLayer = Global.layerWith({
  config: path.join(temp.path, "config"),
  data: path.join(temp.path, "data"),
  cache: path.join(temp.path, "cache"),
  state: path.join(temp.path, "state"),
  tmp: path.join(temp.path, "tmp"),
  bin: path.join(temp.path, "cache", "bin"),
  log: path.join(temp.path, "data", "log"),
  repos: path.join(temp.path, "data", "repos"),
})

const unexpected = (pkg: string) =>
  Effect.fail(new Npm.InstallFailedError({ add: [pkg], dir: "", cause: new Error(`Unexpected Npm call: ${pkg}`) }))

const instances = Layer.effect(
  LocationServiceMap.Service,
  Effect.gen(function* () {
    const map = yield* makeLocationServiceMap((ref: Location.Ref) => Instance.layer(ref, { replacements: bindings }), {
      idleTimeToLive: Duration.infinity,
    })
    const bindings: LayerNode.Replacements = [
      App.node.replace(App.configured({ channel: "latest" })),
      Global.node.replace(globalLayer),
      offlineModels,
      Config.node.replace(Config.configured({ system: false })),
      ConfigPluginSource.node.replace(
        Layer.succeed(
          ConfigPluginSource.Service,
          ConfigPluginSource.Service.of({ operations: () => Effect.succeed([]), changes: () => Stream.never }),
        ),
      ),
      Npm.node.replace(
        Layer.succeed(
          Npm.Service,
          Npm.Service.of({
            add: unexpected,
            resolve: (name) => Effect.succeed({ directory: "", name }),
            check: () => Effect.succeed(false),
            update: unexpected,
            reject: () => Effect.succeed(false),
            which: () => Effect.undefined,
            follows: () => Effect.succeed(false),
          }),
        ),
      ),
      LocationServiceMap.node.replace(Layer.succeed(LocationServiceMap.Service, map)),
      Instance.node.replace(
        Layer.succeed(Instance.Service, { provide: (session) => Effect.provide(map.get(session.location)) }),
      ),
    ]
    return map
  }),
)

const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Bus.node, Global.node, SdkPlugins.node, Project.node, LocationServiceMap.node]),
    [Global.node.replace(globalLayer), offlineModels, LocationServiceMap.node.replace(instances)],
  ),
)

const write = (file: string, content: string) =>
  Effect.promise(async () => {
    await fs.mkdir(path.dirname(file), { recursive: true })
    await fs.writeFile(file, content)
  })

const skill = (name: string, description: string) =>
  ["---", `name: ${name}`, `description: ${description}`, "---", `# ${name}`, ""].join("\n")

const overlay = (directory: string) =>
  Effect.gen(function* () {
    const project = yield* Project.Service
    const global = yield* Global.Service
    const resolved = yield* project.resolve(AbsolutePath.make(directory))
    return path.join(global.config, "project", resolved.id)
  })

const load = (directory: string) =>
  Effect.gen(function* () {
    const locations = yield* LocationServiceMap.Service
    return yield* Effect.gen(function* () {
      const plugins = yield* Plugin.Service
      yield* plugins.awaitActivation
      const skills = yield* Skill.Service
      const agents = yield* Agent.Service
      return { skills: yield* skills.list(), agents: yield* agents.list() }
    }).pipe(
      Effect.scoped,
      Effect.provide(locations.get(Location.Ref.make({ directory: AbsolutePath.make(directory) }))),
    )
  })

describe("project overlay config directory", () => {
  it.live("loads skills, agents and config for its project only and wins over the repo", () =>
    Effect.gen(function* () {
      const repo = yield* tmpdirScoped()
      const other = yield* tmpdirScoped()
      const root = yield* overlay(repo.path)
      yield* write(path.join(repo.path, ".romacode", "skills", "shared", "SKILL.md"), skill("shared", "from repo"))
      yield* write(path.join(repo.path, ".romacode", "agents", "reviewer.md"), "---\ndescription: from repo\n---\nrepo")
      yield* write(
        path.join(repo.path, ".romacode", "romacode.json"),
        JSON.stringify({ agents: { helper: { description: "from repo" } } }),
      )
      yield* write(path.join(root, "skills", "shared", "SKILL.md"), skill("shared", "from overlay"))
      yield* write(path.join(root, "skills", "personal", "SKILL.md"), skill("personal", "from overlay"))
      yield* write(path.join(root, "agents", "reviewer.md"), "---\ndescription: from overlay\n---\noverlay")
      yield* write(
        path.join(root, "romacode.json"),
        JSON.stringify({ agents: { helper: { description: "from overlay" }, mine: { description: "mine" } } }),
      )

      const result = yield* load(repo.path)
      const skills = new Map(result.skills.map((item) => [item.id, item.description]))
      const agents = new Map(result.agents.map((item) => [item.id, item.description]))
      expect(skills.get(Skill.ID.make("personal"))).toBe("from overlay")
      expect(skills.get(Skill.ID.make("shared"))).toBe("from overlay")
      expect(agents.get(Agent.ID.make("reviewer"))).toBe("from overlay")
      expect(agents.get(Agent.ID.make("helper"))).toBe("from overlay")
      expect(agents.get(Agent.ID.make("mine"))).toBe("mine")

      const elsewhere = yield* load(other.path)
      expect(elsewhere.skills.map((item) => item.id)).not.toContain(Skill.ID.make("personal"))
      expect(elsewhere.agents.map((item) => item.id)).not.toContain(Agent.ID.make("mine"))
    }),
  )

  it.live("leaves the overlay alone when project_overlay is off", () =>
    Effect."#;
