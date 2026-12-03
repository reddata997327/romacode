//! Rust counterpart of the TypeScript module `romacode/packages/core/test/environments.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import path from "path"
//   import { Effect, Fiber, Layer, Sink, Stream } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { ExitCode, makeHandle, ProcessId } from "effect/process/ChildProcessSpawner"
//   import { Agent } from "@romacode/core/agent"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Database } from "@romacode/core/database/database"
//   import { Environments } from "@romacode/core/environment/environments"
//   import { Environment, makeMemoryDriver } from "@romacode/core/environment/index"
//   import { WorkspaceConnector } from "@romacode/core/environment/workspace-connector"
//   import { EnvironmentPath } from "@romacode/core/environment/path"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Flag } from "@romacode/core/flag"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { Location } from "@romacode/core/location"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Permission } from "@romacode/core/permission"
//   import { PermissionPolicy } from "@romacode/core/permission/policy"
//   import { PermissionSaved } from "@romacode/core/permission/saved"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { Project } from "@romacode/core/project"
//   import { ToolSearch } from "@romacode/core/tool/search"
//   import { ProjectTable } from "@romacode/core/project/sql"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const bytes = (value: string) => new TextEncoder().encode(value)
const text = (value: Uint8Array) => new TextDecoder().decode(value)

describe("EnvironmentPath", () => {
  const cases: ReadonlyArray<readonly [string, { environment: string; path: string } | undefined]> = [
    ["local:/tmp/out.txt", { environment: "local", path: "/tmp/out.txt" }],
    ["local:~/notes.md", { environment: "local", path: "~/notes.md" }],
    ["wrk_01JXYZ:/workspace/app.ts", { environment: "wrk_01JXYZ", path: "/workspace/app.ts" }],
    ["wrk_:/x", undefined],
    ["local:relative", undefined],
  ]

  for (const [input, expected] of cases) {
    test(`parse ${JSON.stringify(input)}`, () => {
      const parsed = EnvironmentPath.parse(input)
      expect(parsed && { environment: `${parsed.environment}`, path: parsed.path }).toEqual(expected)
    })
  }

  test("local() escapes environment-shaped paths", () => {
    expect(EnvironmentPath.local("local:/tmp")).toBe("./local:/tmp")
    expect(EnvironmentPath.local("wrk_1:/app")).toBe("./wrk_1:/app")
    expect(EnvironmentPath.local("gpu:/work")).toBe("./gpu:/work")
    expect(EnvironmentPath.local("src/index.ts")).toBe("src/index.ts")
  })
})

const makeSandboxDriver = (
  calls: string[],
  target: Environment.Driver = makeMemoryDriver(),
  options?: Environment.Driver["options"],
) =>
  WorkspaceDriver.make({
    ...(options !== undefined ? { options } : {}),
    create: ({ workspaceID }) => {
      calls.push("create")
      return Effect.succeed({ binding: { workspaceID } })
    },
    connect: () => {
      calls.push("connect")
      return Effect.succeed(target)
    },
    suspendForIdle: () => Effect.void,
    destroy: () => Effect.void,
  })

const buildLayer = (options: {
  readonly directory: AbsolutePath
  readonly dataDirectory?: string
  readonly workspaceID?: Workspace.ID
  readonly driver: WorkspaceDriver.Interface
  readonly drivers?: Readonly<Record<string, WorkspaceDriver.Interface>>
  readonly machinesFlag?: boolean
  readonly denyExternal?: boolean
  readonly environment?: Environment.Interface
  readonly keepWarm?: number
}) =>
  AppNodeBuilder.build(
    LayerNode.group([
      Database.node,
      Environment.node,
      Environments.node,
      FileAccess.node,
      Machines.node,
      Permission.node,
      PermissionSaved.node,
      SessionCwdInstructions.node,
      Shell.node,
      Workspace.node,
    ]),
    [
      ...(options.environment
        ? [Environment.node.replace(Layer.succeed(Environment.Service, options.environment))]
        : []),
      ...(options.keepWarm !== undefined
        ? [Workspace.node.replace(Workspace.configured({ keepWarm: options.keepWarm, pollInterval: null }))]
        : []),
      Location.node.replace(
        Layer.succeed(
          Location.Service,
          Location.Service.of(location({ directory: options.directory, workspaceID: options.workspaceID })),
        ),
      ),
      Global.node.replace(
        Global.layerWith({
          config: options.dataDirectory ?? options.directory,
          data: options.dataDirectory ?? options.directory,
          tmp: options.dataDirectory ?? options.directory,
        }),
      ),
      PersistentPty.node.replace(disabledPersistentPtyLayer),
      Flag.node.replace(Flag.testLayer([], { overrides: options.machinesFlag === false ? "-machines" : "machines" })),
      InstructionDiscovery.node.replace(
        Layer.mock(InstructionDiscovery.Service, { project: true, global: true, claude: true }),
      ),
      ...(options.denyExternal
        ? [
            Permission.node.replace(
              Layer.mock(Permission.Service, {
                allows: () => Effect.succeed(false),
                assert: (input) =>
                  Effect.fail(
                    new Permission.BlockedError({
                      permission: input.action,
                      resources: [...input.resources],
                      rules: [],
                    }),
                  ),
              }),
            ),
          ]
        : []),
      WorkspaceConnector.node.replace(Workspace.connectorNode),
      WorkspaceDriver.node.replace(WorkspaceDriver.registryNode({ fake: options.driver, ...options.drivers })),
    ],
  )

const it = testEffect(Layer.empty)

const invocation = (sessionID: SessionSchema.ID, tag: string) => ({
  sessionID,
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make(`msg_${tag}`),
  id: Tool.CallID.make(`call_${tag}`),
})

const seedSession = (directory: string, id: SessionSchema.ID, permission: Permission.Ruleset) =>
  Effect.gen(function* () {
    const db = (yield* Database.Service).db
    yield* db
      .insert(ProjectTable)
      .values({ id: Project.ID.global, worktree: AbsolutePath.make(directory), sandboxes: [] })
      .onConflictDoNothing()
      .run()
      .pipe(Effect.orDie)
    yield* db
      .insert(SessionTable)
      .values({ id, project_id: Project.ID.global, directory, slug: id, version: "test", permission })
      .run()
      .pipe(Effect.orDie)
  })

describe("Environments", () => {
  it.live("resolves local to the server host and fails loudly for removed machines", () =>
    Effect.gen(function* () {
      const tmp = yield* tmpdirScoped()
      const layer = buildLayer({ directory: AbsolutePath.make(tmp.path), driver: makeSandboxDriver([]) })

      yield* Effect.gen(function* () {
        const environments = yield* Environments.Service
        const local = yield* environments.get(Environment.localID)
        expect(local.id).toBe(Environment.localID)
        expect(local.local).toBe(true)

        const removedID = Environment.ID.make("ghost")
        const removed = yield* environments.get(removedID)
        const removedRead = yield* removed.files.read("/x").pipe(Effect.flip)
        expect(removedRead).toBeInstanceOf(Environment.Failed)
        expect(removedRead.cause).toBeInstanceOf(Machines.NotFound)
        expect(yield* environments.lookup(removedID).pipe(Effect.flip)).toBeInst"#;
