//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-shell-target-environment.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Bus } from "@romacode/core/bus"
//   import { Context, Effect, Layer, Sink, Stream } from "effect"
//   import { ChildProcess, ChildProcessSpawner } from "effect/process"
//   import { ExitCode, makeHandle, ProcessId } from "effect/process/ChildProcessSpawner"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeLocationNode } from "@romacode/util/effect/app-node"
//   import { Global } from "@romacode/util/global"
//   import { Agent } from "@romacode/core/agent"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Flag } from "@romacode/core/flag"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import { Permission } from "@romacode/core/permission"
//   import { PersistentPty } from "@romacode/core/persistent-pty"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { Shell } from "@romacode/core/shell"
//   import { ShellSelect } from "@romacode/core/shell/select"
//   import { Tool } from "@romacode/core/tool"
//   import { Workspace } from "@romacode/core/workspace"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const shellToolNode = makeLocationNode({
  name: "test/shell-tool-plugin",
  layer: Layer.effectDiscard(registerToolPlugin(ShellTool.Plugin)),
  deps: [
    Agent.node,
    Config.node,
    Environment.node,
    FileAccess.node,
    Flag.node,
    Permission.node,
    Session.node,
    Job.node,
    Location.node,
    Shell.node,
    Shell.daemonNode,
    ShellSelect.node,
    Bus.node,
    Tool.node,
  ],
})

const sessionID = Session.ID.make("ses_shell_target_environment_test")
const it = testEffect(Layer.succeed(Flag.Overrides, undefined))
// A foreground command never reaches its session; `Layer.mock` only fills in functions.
const revert: Session.Interface["revert"] = {
  stage: () => Effect.die("unused"),
  clear: () => Effect.die("unused"),
  commit: () => Effect.die("unused"),
}

// Runs `echo elsewhere` in a working directory whose environment is not the session's object and has the given
// id, and reports which spawner started it and whether the process daemon was asked first.
const run = (id: Environment.ID, workspaceID?: Workspace.ID) =>
  withTempDir((tmp) =>
    Effect.gen(function* () {
      const targetSpawns: ChildProcess.Command[] = []
      const sessionSpawns: ChildProcess.Command[] = []
      const daemonCommands: string[] = []
      // The host's files, so the working directory exists there, and a spawner that starts no process: a command
      // elsewhere gets none of this machine's variables, which a real shell on Windows may not start without.
      const output = Stream.succeed(Buffer.from("elsewhere"))
      const host = Context.get(yield* Layer.build(hostEnvironmentLayer), Environment.Service)
      const other = elsewhere(tmp.path, {
        // With the session's id this is the host, which hosts the server only outside a workspace. With any other
        // id it is a machine.
        ...(id === Environment.localID
          ? { ...host, local: workspaceID === undefined }
          : { files: host.files, ...machineOptions }),
        id,
        spawner: ChildProcessSpawner.make((command) =>
          Effect.sync(() => {
            targetSpawns.push(command)
            return makeHandle({
              pid: ProcessId(1),
              exitCode: Effect.succeed(ExitCode(0)),
              isRunning: Effect.succeed(false),
              kill: () => Effect.void,
              stdin: Sink.drain,
              stdout: output,
              stderr: Stream.empty,
              all: output,
              getInputFd: () => Sink.drain,
              getOutputFd: () => Stream.empty,
              unref: Effect.succeed(Effect.void),
            })
          }),
        ),
      })
      // A process daemon that is available, so a local command would go to it before any spawner.
      const daemon = Shell.Daemon.of({
        at: () =>
          Effect.succeed({
            get: () => undefined,
            list: () => [],
            create: (input) =>
              Effect.sync(() => daemonCommands.push(input.info.command)).pipe(
                Effect.andThen(Effect.fail(new PersistentPty.UnavailableError({ message: "recording only" }))),
              ),
            timeout: () => Effect.void,
            stop: () => Effect.void,
            remove: () => Effect.void,
          }),
        watch: () => Effect.void,
        handoffPrepared: () => false,
      })

      return yield* Effect.gen(function* () {
        const registry = yield* Tool.Service
        const shells = yield* ShellSelect.Service
        // The program comes from the plugin's compatible shell, so ask the same way.
        const shell = workspaceID === undefined ? undefined : yield* shells.resolve({ priority: "compat" })
        expect(
          yield* executeTool(registry, {
            sessionID,
            ...toolIdentity,
            call: { type: "tool-call", id: "call-shell", name: "shell", input: { command: "echo elsewhere" } },
          }),
        ).toMatchObject({ status: "completed", output: { exitCode: 0, output: "elsewhere" } })
        return { targetSpawns, sessionSpawns, daemonCommands, shell }
      }).pipe(
        Effect.provide(
          AppNodeBuilder.build(LayerNode.group([Tool.node, shellToolNode, ShellSelect.node]), [
            ...other.replacements,
            ...(workspaceID === undefined
              ? []
              : [
                  Location.node.replace(
                    Layer.succeed(
                      Location.Service,
                      Location.Service.of({
                        ...location({ directory: AbsolutePath.make(tmp.path) }),
                        workspaceID,
                      }),
                    ),
                  ),
                ]),
            Environment.node.replace(recordingEnvironmentLayer(sessionSpawns)),
            Shell.daemonNode.replace(Layer.succeed(Shell.Daemon, daemon)),
            PersistentPty.node.replace(disabledPersistentPtyLayer),
            Session.node.replace(Layer.mock(Session.Service, { revert })),
            Config.node.replace(Config.testLayer()),
            Global.node.replace(tempGlobalLayer),
          ]),
        ),
      )
    }),
  )

describe("shell tool", () => {
  it.live("runs its command in the resolved working directory's environment, not the session's", () =>
    Effect.gen(function* () {
      const ran = yield* run(Environment.ID.make("elsewhere"))
      expect(ran.daemonCommands).toEqual([])
      expect(ran.targetSpawns).toHaveLength(1)
      expect(ran.targetSpawns[0]).toMatchObject({ args: expect.arrayContaining(["echo elsewhere"]) })
      expect(ran.sessionSpawns).toEqual([])
    }),
  )

  it.live("treats an environment with the session's id as the session's machine", () =>
    Effect.gen(function* () {
      const ran = yield* run(Environment.localID)
      // Local, so the daemon is asked first; it is unavailable here, and the command falls back to the spawner.
      expect(ran.daemonCommands).toEqual(["echo elsewhere"])
      expect(ran.targetSpawns).toHav"#;
