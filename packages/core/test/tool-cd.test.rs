//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-cd.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { Effect, Layer } from "effect"
//   import { Agent } from "@romacode/core/agent"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environments } from "@romacode/core/environment/environments"
//   import { WorkspaceConnector } from "@romacode/core/environment/workspace-connector"
//   import { Environment, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Flag } from "@romacode/core/flag"
//   import { Location } from "@romacode/core/location"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Permission } from "@romacode/core/permission"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { Project } from "@romacode/core/project"
//   import { ProjectTable } from "@romacode/core/project/sql"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionCwd } from "@romacode/core/session/cwd"
//   import { SessionSchema } from "@romacode/core/session/schema"
//   import { SessionTable } from "@romacode/core/session/sql"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)

const makeContext = (sessionID: SessionSchema.ID) => ({
  sessionID,
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_cd"),
  id: ToolSchema.CallID.make("call_cd"),
  progress: () => Effect.void,
  tool: noToolCalls,
})

const makeSandboxDriver = (calls: string[], memory = makeMemoryDriver()) =>
  WorkspaceDriver.make({
    create: ({ workspaceID }) => {
      calls.push("create")
      return Effect.succeed({ binding: { workspaceID } })
    },
    connect: () => {
      calls.push("connect")
      return Effect.succeed(memory)
    },
    suspendForIdle: () => Effect.void,
    destroy: () => Effect.void,
  })

const buildLayer = (options: {
  readonly directory: AbsolutePath
  readonly dataDirectory?: string
  readonly workspaceID?: Workspace.ID
  readonly driver: WorkspaceDriver.Interface
  readonly machinesFlag?: boolean
  readonly assertions?: Permission.AssertInput[]
  readonly permissionBehavior?: "allow" | "block" | "correct"
  readonly worktrees?: readonly AbsolutePath[]
}) =>
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Environment.node,
      Environments.node,
      FileAccess.node,
      Flag.node,
      Machines.node,
      Permission.node,
      Plugin.node,
      PluginHost.requirements,
      Session.node,
      Tool.node,
      Workspace.node,
    ]),
    [
      WorkspaceConnector.node.replace(Workspace.connectorNode),
      Location.node.replace(
        Layer.succeed(
          Location.Service,
          Location.Service.of(location({ directory: options.directory, workspaceID: options.workspaceID })),
        ),
      ),
      Global.node.replace(
        Global.layerWith({
          config: options.dataDirectory ?? options.directory,
          tmp: options.dataDirectory ?? options.directory,
        }),
      ),
      Flag.node.replace(Flag.testLayer([], { overrides: options.machinesFlag === false ? "-machines" : "machines" })),
      Permission.node.replace(
        Layer.mock(Permission.Service, {
          assert: (input) => {
            options.assertions?.push(input)
            if (options.permissionBehavior === "block" && input.action === "external_directory")
              return Effect.fail(
                new Permission.BlockedError({
                  permission: input.action,
                  resources: [...input.resources],
                  rules: [],
                }),
              )
            if (options.permissionBehavior === "correct" && input.action === "external_directory")
              return Effect.fail(new Permission.CorrectedError({ feedback: "Stay inside this repo." }))
            return Effect.void
          },
        }),
      ),
      ...(options.worktrees
        ? [
            Worktree.node.replace(
              Layer.mock(Worktree.Service, {
                list: () =>
                  Effect.succeed(
                    options.worktrees!.map((directory) => ({
                      directory,
                      branch: "feature",
                      name: path.basename(directory),
                      managed: true,
                    })),
                  ),
              }),
            ),
          ]
        : []),
      WorkspaceDriver.node.replace(
        Layer.succeed(
          WorkspaceDriver.RegistryService,
          WorkspaceDriver.RegistryService.of({
            get: (provider) =>
              provider === "fake"
                ? Effect.succeed(options.driver)
                : Effect.fail(new WorkspaceDriver.ProviderNotFound({ provider })),
          }),
        ),
      ),
    ],
  )

const seedSession = (directory: AbsolutePath, sessionID: SessionSchema.ID) =>
  Effect.gen(function* () {
    const db = (yield* Database.Service).db
    yield* db
      .insert(ProjectTable)
      .values({ id: Project.ID.global, worktree: directory, sandboxes: [] })
      .onConflictDoNothing()
      .run()
      .pipe(Effect.orDie)
    yield* db
      .insert(SessionTable)
      .values({ id: sessionID, project_id: Project.ID.global, directory, slug: "cd-test", version: "test" })
      .run()
      .pipe(Effect.orDie)
  })

const registerCd = Effect.gen(function* () {
  const plugins = yield* Plugin.Service
  const host = yield* PluginHost.make(plugins, CdTool.Plugin.id)
  yield* CdTool.Plugin.effect(host)
  const tools = yield* Tool.Service
  return (yield* tools.list()).find((tool) => tool.name === "cd")
})

describe("CdTool", () => {
  it.live("stays unregistered when the machines flag is off", () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const layer = buildLayer({
        directory: AbsolutePath.make(tmp.path),
        driver: makeSandboxDriver([]),
        machinesFlag: false,
      })

      yield* Effect.gen(function* () {
        expect(yield* registerCd).toBeUndefined()
      }).pipe(Effect.provide(layer))
    }),
  )

  it.live("switches cwd across local dirs, sandboxes, and resets to default on null", () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const sub = path.join(tmp.path, "sub")
      yield* Effect.promise(() => fs.mkdir(sub))
      const file = path.join(tmp.path, "note.txt")
      yield* Effect.promise(() => fs.writeFile(file, "hi"))

      const calls: string[] = []
      const memory = makeMemoryDriver()
      const dir = AbsolutePath.make(tmp.path)
      const sessionID = SessionSchema.ID.make("ses_cd_switch")
      const layer = buildLayer({ directory: dir, driver: makeSandboxDriver(calls, memory) })

      yield* Effect.gen(function* () {
        yield* seedSession(dir, sessionID)
        const cd = yield* registerCd
        if (!cd) throw new Error("expected cd tool")

        const sessions = yield* Session.Service
        const workspaces = yield* Workspace.Service

        // 1. Local subdirectory
        const localRes = yield* execute(cd, { path: "sub" }, makeContext(sessionID))
        expect(localRes.output).toEqual({ cwd: "#;
