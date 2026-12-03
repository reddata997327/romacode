//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-cwd.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { eq } from "drizzle-orm"
//   import { Effect, Fiber, Layer } from "effect"
//   import type { ChildProcess } from "effect/process"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { Environments } from "@romacode/core/environment/environments"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { FileMutation } from "@romacode/core/file-mutation"
//   import { FileWrite } from "@romacode/core/file-write"
//   import { Flag } from "@romacode/core/flag"
//   import { Formatter } from "@romacode/core/formatter"
//   import { Image } from "@romacode/core/image"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Permission } from "@romacode/core/permission"
//   import { PersistentPty } from "@romacode/core/persistent-pty"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Durable state: create, set, inherit and reload, with no filesystem or machine behind it.
const state = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Bus.node,
      SessionProjector.node,
      SessionStore.node,
      Session.node,
      InstructionEntry.node,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      Project.node.replace(globalProjectNode),
      LocationServiceMap.node.replace(promptLocationNode),
      SessionExecution.node.replace(SessionExecution.noopLayer),
    ],
  ),
)

const local = Location.Ref.make({ directory: AbsolutePath.make("/project") })
const gpu = Environment.ID.make("gpu")
const gpuCwd = { absolute: AbsolutePath.make("/work/app"), environment: { id: gpu } }
const otherGpuCwd = { absolute: AbsolutePath.make("/work/other"), environment: { id: gpu } }

describe("Session cwd", () => {
  state.effect("creates a session with a cwd and leaves Session.Info metadata clean", () =>
    Effect.gen(function* () {
      const sessions = yield* Session.Service
      const created = yield* sessions.create({ location: local, cwd: gpuCwd })

      expect(yield* sessions.cwd(created.id)).toEqual(gpuCwd)
      expect(created.metadata).toBeUndefined()
      expect((yield* sessions.get(created.id)).metadata).toBeUndefined()
    }),
  )

  state.effect("sets and clears a session's cwd", () =>
    Effect.gen(function* () {
      const sessions = yield* Session.Service
      const created = yield* sessions.create({ location: local })
      expect(yield* sessions.cwd(created.id)).toBeUndefined()

      yield* sessions.setCwd({ sessionID: created.id, cwd: gpuCwd })
      expect(yield* sessions.cwd(created.id)).toEqual(gpuCwd)

      yield* sessions.setCwd({ sessionID: created.id, cwd: undefined })
      expect(yield* sessions.cwd(created.id)).toBeUndefined()
    }),
  )

  state.effect("lets a child inherit its parent's cwd, and overrides it when given one", () =>
    Effect.gen(function* () {
      const sessions = yield* Session.Service
      const parent = yield* sessions.create({ location: local, cwd: gpuCwd })
      const inheriting = yield* sessions.create({ parentID: parent.id })
      const overriding = yield* sessions.create({ parentID: parent.id, cwd: otherGpuCwd })

      expect(yield* sessions.cwd(inheriting.id)).toEqual(gpuCwd)
      expect(yield* sessions.cwd(overriding.id)).toEqual(otherGpuCwd)
      // Inheritance is a fact at creation; the parent does not remain a later source of truth.
      yield* sessions.setCwd({ sessionID: parent.id, cwd: undefined })
      expect(yield* sessions.cwd(inheriting.id)).toEqual(gpuCwd)
    }),
  )

  state.effect("keeps experimental cwd isolated from caller metadata updates", () =>
    Effect.gen(function* () {
      const sessions = yield* Session.Service
      const created = yield* sessions.create({ location: local, cwd: gpuCwd, metadata: { source: "test" } })
      expect(yield* sessions.cwd(created.id)).toEqual(gpuCwd)
      expect(created.metadata).toEqual({ source: "test" })

      yield* sessions.setMetadata({
        sessionID: created.id,
        metadata: { source: "updated", $romacode_experimental_cwd: otherGpuCwd },
      })
      const afterMeta = yield* sessions.get(created.id)
      expect(yield* sessions.cwd(created.id)).toEqual(gpuCwd)
      expect(afterMeta.metadata).toEqual({ source: "updated" })

      yield* sessions.setCwd({ sessionID: created.id, cwd: undefined })
      const cleared = yield* sessions.get(created.id)
      expect(yield* sessions.cwd(created.id)).toBeUndefined()
      expect(cleared.metadata).toEqual({ source: "updated" })
    }),
  )
})

describe("Session cwd in a workspace environment", () => {
  state.effect("ignores a stored local or paired-machine cwd inside a wrk_ sandbox environment", () =>
    Effect.gen(function* () {
      const sessions = yield* Session.Service
      const sandbox = Environment.workspace(Workspace.ID.make("wrk_cwd_test"), Environment.makeMemoryDriver())
      const fromLocal = yield* sessions.create({
        location: local,
        cwd: { absolute: AbsolutePath.make("/project/src"), environment: { id: Environment.localID } },
      })
      const fromMachine = yield* sessions.create({ location: local, cwd: gpuCwd })
      const own = yield* sessions.create({
        location: local,
        cwd: { absolute: AbsolutePath.make("/workspace/app"), environment: { id: sandbox.id } },
      })
      const current = (id: Session.ID) =>
        SessionCwd.current(id).pipe(
          Effect.provideService(Environment.Service, sandbox),
          Effect.provide(Flag.testLayer([], { overrides: "machines" })),
        )

      expect(yield* current(fromLocal.id)).toBeUndefined()
      expect(yield* current(fromMachine.id)).toBeUndefined()
      expect(`${(yield* current(own.id))?.absolute}`).toBe("/workspace/app")
      expect((yield* current(own.id))?.environment.id).toBe(sandbox.id)
    }),
  )
})

const sessionID = Session.ID.make("ses_session_cwd_test")

const toolPlugins = makeLocationNode({
  name: "test/session-cwd-tools",
  layer: Layer.effectDiscard(
    Effect.all(
      [registerToolPlugin(ReadTool.Plugin), registerToolPlugin(WriteTool.Plugin), registerToolPlugin(ShellTool.Plugin)],
      { discard: true },
    ),
  ),
  deps: [
    Agent.node,
    Bus.node,
    Config.node,
    Environment.node,
    FileAccess.node,
    FileMutation.node,
    FileWrite.node,
    Flag.node,
    Formatter.node,
    FSUtil.node,
    Image.node,
    InstructionDiscovery.node,
    Job.node,
    Location.node,
    Permission.node,
    PersistentPty.node,
    Ripgrep.node,
    Session.node,
    SessionInstructions.node,
    Shell.node,
    Shell.daemonNode,
    ShellSelect.node,
    Skill.node,
    Tool.node,
  ],
})

const revert: Session.Interface["revert"] = {
  stage: () => Effect.die("unused"),
  clear: () => Effect.die("unused"),
  commit: () => Effect.die("unused"),
}

interface Fixture {
  readonly directory: str"#;
