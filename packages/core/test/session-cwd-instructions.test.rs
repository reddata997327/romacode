//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-cwd-instructions.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import os from "os"
//   import { posix } from "node:path"
//   import { Effect, Layer } from "effect"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Environments } from "@romacode/core/environment/environments"
//   import { WorkspaceConnector } from "@romacode/core/environment/workspace-connector"
//   import { Workspace } from "@romacode/core/workspace"
//   import { WorkspaceDriver } from "@romacode/core/workspace/driver"
//   import { Global } from "@romacode/util/global"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { InstructionBuiltIns } from "@romacode/core/instructions/builtins"
//   import { Instructions } from "@romacode/core/instructions/index"
//   import { Location } from "@romacode/core/location"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { SessionCwd } from "@romacode/core/session/cwd"
//   import { SessionCwdInstructions } from "@romacode/core/session/cwd-instructions"
//   import { InstructionState } from "@romacode/core/session/instruction-state"
//   import { SessionSchema } from "@romacode/core/session/schema"
//   import { SessionTable } from "@romacode/core/session/sql"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const directory = AbsolutePath.make("/project")
const temporary = os.tmpdir()
const bytes = (value: string) => new TextEncoder().encode(value)

const machine = (name: string) =>
  Environment.make(Environment.ID.make(name), Environment.makeMemoryDriver(), { path: posix })

/** A machine whose file reads fail while it is offline, to model a paired machine that drops. */
const flaky = (name: string) => {
  const memory = machine(name)
  const state = { offline: false }
  const environment: Environment.Interface = {
    ...memory,
    files: {
      ...memory.files,
      read: (path, range) =>
        state.offline
          ? Effect.fail(new Environment.Failed({ path, cause: new Error("offline") }))
          : memory.files.read(path, range),
    },
  }
  return { state, environment }
}

const at = (environment: Environment.Interface, absolute: string): SessionCwd.Resolved => ({
  absolute: AbsolutePath.make(absolute),
  environment,
})

const layer = (options?: {
  readonly claude?: boolean
  readonly project?: boolean
  readonly loc?: ReturnType<typeof location>
}) =>
  AppNodeBuilder.build(
    LayerNode.group([Database.node, Environment.node, InstructionBuiltIns.node, SessionCwdInstructions.node]),
    [
      Location.node.replace(
        Layer.succeed(Location.Service, Location.Service.of(options?.loc ?? location({ directory }))),
      ),
      Global.node.replace(Global.layerWith({ config: temporary, tmp: temporary })),
      // The machines here are in-memory environments that stay connected; an offline one fails its reads instead.
      Environments.node.replace(
        Layer.mock(Environments.Service, { availability: () => Effect.succeed({ _tag: "Ready" }) }),
      ),
      InstructionDiscovery.node.replace(
        Layer.mock(InstructionDiscovery.Service, {
          project: options?.project ?? true,
          global: true,
          claude: options?.claude ?? true,
        }),
      ),
    ],
  )

const it = testEffect(layer())
const withoutClaude = testEffect(layer({ claude: false }))
const withoutProject = testEffect(layer({ project: false }))
const nestedLocation = testEffect(
  layer({
    loc: location(
      { directory: AbsolutePath.make("/repo/packages/core") },
      { projectDirectory: AbsolutePath.make("/repo") },
    ),
  }),
)

/** What a step sees: the built-in environment block plus the working directory's instructions. */
const load = (cwd: SessionCwd.Resolved | undefined, sessionID?: SessionSchema.ID) =>
  Effect.gen(function* () {
    const builtins = yield* InstructionBuiltIns.Service
    const env = yield* Environment.Service
    const instructions = yield* SessionCwdInstructions.Service
    const environment = yield* builtins.load({ cwd: cwd && SessionCwd.describe(cwd, env.id) })
    return Instructions.combine([environment, yield* instructions.load(cwd, sessionID)])
  })

describe("SessionCwdInstructions", () => {
  it.effect("adds nothing when the session has no cwd", () =>
    Effect.gen(function* () {
      const builtins = yield* InstructionBuiltIns.Service
      const baseline = yield* readInitial(yield* builtins.load())
      const loaded = yield* readInitial(yield* load(undefined))

      expect(loaded).toEqual(baseline)
      expect(loaded.values["core/cwd-instructions"]).toBeUndefined()
      expect(loaded.text).toContain(`  Working directory: ${directory}`)
      expect(loaded.text).toContain(`  Workspace root folder: ${directory}`)
    }),
  )

  it.effect("adds nothing when the cwd is this Location's own directory", () =>
    Effect.gen(function* () {
      const local = Environment.make(Environment.localID, Environment.makeMemoryDriver(), {
        local: true,
        path: posix,
      })
      yield* local.files.mkdir(directory)
      yield* local.files.write(`${directory}/AGENTS.md`, bytes("Local rules"))

      const builtins = yield* InstructionBuiltIns.Service
      const baseline = yield* readInitial(yield* builtins.load())
      const loaded = yield* readInitial(yield* load(at(local, directory)))

      expect(loaded).toEqual(baseline)
    }),
  )

  it.effect("reports a machine cwd and loads its AGENTS.md", () =>
    Effect.gen(function* () {
      const gpu = machine("gpu")
      yield* gpu.files.mkdir("/work/app")
      yield* gpu.files.write("/work/app/AGENTS.md", bytes("Use pnpm."))

      const loaded = yield* readInitial(yield* load(at(gpu, "/work/app")))

      expect(loaded.values["core/environment"]).toBe(
        [
          "<env>",
          "  Working directory: gpu:/work/app",
          "  Machine: gpu",
          "  Commands and relative paths run on gpu, not on this server.",
          "</env>",
        ].join("\n"),
      )
      expect(loaded.text).toContain("Instructions from: gpu:/work/app/AGENTS.md\nUse pnpm.")
    }),
  )

  it.effect("prefers AGENTS.md over CLAUDE.md and falls back to CLAUDE.md alone", () =>
    Effect.gen(function* () {
      const gpu = machine("gpu")
      yield* gpu.files.mkdir("/work/app")
      yield* gpu.files.write("/work/app/AGENTS.md", bytes("Agents rules"))
      yield* gpu.files.write("/work/app/CLAUDE.md", bytes("Claude rules"))

      const both = yield* readInitial(yield* load(at(gpu, "/work/app")))
      expect(both.text).toContain("Instructions from: gpu:/work/app/AGENTS.md\nAgents rules")
      expect(both.text).not.toContain("Claude rules")

      yield* gpu.files.remove("/work/app/AGENTS.md")
      const claude = yield* readInitial(yield* load(at(gpu, "/work/app")))
      expect(claude.text).toContain("Instructions from: gpu:/work/app/CLAUDE.md\nClaude rules")
    }),
  )

  withoutClaude.effect("reads only AGENTS.md when CLAUDE.md is not configured", () => {
    const gpu = machine("gpu")
    return Effect.gen(function* () {
      yield* gpu.files.mkdir("/work/app")
      yield* gpu.files.write("/work/app/CLAUDE.md", bytes("Claude rules"))

      const loaded = yield* readInitial(yield* load(at(gpu, "/work/app")))
      expect(loaded.values["core/cwd-instructions"]).t"#;
