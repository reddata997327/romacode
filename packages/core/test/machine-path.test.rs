//! Rust counterpart of the TypeScript module `romacode/packages/core/test/machine-path.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "fs/promises"
//   import path from "path"
//   import { describe, expect, test } from "bun:test"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { AppProcess } from "@romacode/util/process"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Environments } from "@romacode/core/environment/environments"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { FileMutation } from "@romacode/core/file-mutation"
//   import { FileWrite } from "@romacode/core/file-write"
//   import { Flag } from "@romacode/core/flag"
//   import { Formatter } from "@romacode/core/formatter"
//   import { Image } from "@romacode/core/image"
//   import { InstructionDiscovery } from "@romacode/core/instruction-discovery"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import { Machine } from "@romacode/core/machine/index"
//   import { EnvironmentPath } from "@romacode/core/environment/path"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Permission } from "@romacode/core/permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_machine_path_test")

const toolPlugins = makeLocationNode({
  name: "test/machine-path-tools",
  layer: Layer.effectDiscard(
    Effect.all(
      [
        registerToolPlugin(ReadTool.Plugin),
        registerToolPlugin(WriteTool.Plugin),
        registerToolPlugin(EditTool.Plugin),
        registerToolPlugin(PatchTool.Plugin),
        registerToolPlugin(ShellTool.Plugin),
        registerToolPlugin(GrepTool.Plugin),
        registerToolPlugin(GlobTool.Plugin),
      ],
      { discard: true },
    ),
  ),
  deps: [
    Agent.node,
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
    Bus.node,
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
  readonly directory: string
  readonly assertions: Permission.AssertInput[]
  readonly processes: ChildProcess.Command[]
}

const graph = (fixture: Fixture, realPermissions = false) =>
  AppNodeBuilder.build(
    LayerNode.group([
      Agent.node,
      Bus.node,
      Database.node,
      Environments.node,
      Permission.node,
      Tool.node,
      toolPlugins,
      FileAccess.node,
      FileMutation.node,
      Flag.node,
      Formatter.node,
      Location.node,
      Machines.node,
      PluginHooks.node,
      ShellSelect.node,
      Bus.node,
    ]),
    [
      Location.node.replace(
        Layer.succeed(
          Location.Service,
          Location.Service.of(location({ directory: AbsolutePath.make(fixture.directory) })),
        ),
      ),
      AppProcess.node.replace(
        Layer.effect(
          AppProcess.Service,
          Effect.gen(function* () {
            const processes = yield* AppProcess.Service
            return AppProcess.Service.of({
              ...processes,
              run: (command, options) =>
                Effect.sync(() => void fixture.processes.push(command)).pipe(
                  Effect.andThen(processes.run(command, options)),
                ),
            })
          }),
        ).pipe(Layer.provide(LayerNode.compile(AppProcess.node))),
      ),
      ...(realPermissions
        ? []
        : [
            Permission.node.replace(
              permissionLayer({
                assert: (input) => Effect.sync(() => void fixture.assertions.push(input)),
              }),
            ),
          ]),
      PersistentPty.node.replace(disabledPersistentPtyLayer),
      Session.node.replace(Layer.mock(Session.Service, { revert })),
      Config.node.replace(Config.testLayer()),
      Global.node.replace(tempGlobalLayer),
    ],
  )

const fixture = (directory: string): Fixture => ({ directory, assertions: [], processes: [] })

const connected = (machines: Machines.Interface, name: string, system?: Parameters<typeof makeWorker>[2]) =>
  Effect.gen(function* () {
    const id = yield* machines.add(name)
    const worker = yield* makeWorker({ connect: (connection) => machines.connect(id, connection) }, undefined, system)
    yield* worker.restore
    return { id, worker }
  })

const call = (name: string, input: unknown, id = `call-${name}`) => ({
  sessionID,
  ...toolIdentity,
  call: { type: "tool-call" as const, id, name, input },
})

const text = (value: Uint8Array) => new TextDecoder().decode(value)
const bytes = (value: string) => new TextEncoder().encode(value)
const slash = (value: string) => value.replaceAll("\\", "/")

const on = testEffect(Layer.succeed(Flag.Overrides, "machines"))
const off = testEffect(Layer.succeed(Flag.Overrides, "-machines"))

on.live("reads, writes and runs commands on a paired machine without requesting approval under default rules", () =>
  withTempDir((tmp) =>
    Effect.gen(function* () {
      const database = yield* Database.Service
      yield* database.db
        .insert(ProjectTable)
        .values({ id: Project.ID.global, worktree: AbsolutePath.make(tmp.path), sandboxes: [] })
        .run()
        .pipe(Effect.orDie)
      yield* database.db
        .insert(SessionTable)
        .values({
          id: sessionID,
          project_id: Project.ID.global,
          directory: tmp.path,
          slug: "test",
          version: "test",
          agent: toolIdentity.agent,
        })
        .run()
        .pipe(Effect.orDie)
      const agents = yield* Agent.Service
      yield* agents.transform((editor) => editor.update(toolIdentity.agent, () => {}))
      const bus = yield* Bus.Service
      const prompts: string[] = []
      const unsubscribe = yield* bus.listen((event) =>
        Effect.sync(() => {
          if (event.type === Permission.Event.Asked.type) prompts.push(event.type)
        }),
      )
      yield* Effect.addFinalizer(() => unsubscribe)
      const machines = yield* Machines.Service
      const { id, worker } = yield* connected(machines, "gpu")
      const machine = yield* machines.get(id)
      yield* machine.files.mkdir("/work")
      yield* machine.files.write("/work/a.txt", bytes("before\n"))
      const registry = yield* Tool.Service
      expect(yield* executeTool(registry, call("read", { path: "gpu:/work/a.txt" }))).toMatchObject({
        status: "completed",
        output: { type: "text", content: "before\n" },
      })
      expect(
        yield* executeTool(registry, call("write", { path: "gpu:/work/a.txt", content: "after\n" })),
      ).toMatchObject({ status: "completed" })
      expect(text((yield* machine.files.read("/work/a.txt")).bytes)).toBe("after\n")
      const running = yield* Effect.forkChild(
        executeTool(registry, call("shell", { command: "p"#;
