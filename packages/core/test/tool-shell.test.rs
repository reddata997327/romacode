//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-shell.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import fs from "fs/promises"
//   import { realpathSync, watch } from "node:fs"
//   import os from "os"
//   import path from "path"
//   import { describe, expect } from "bun:test"
//   import { Cause, Deferred, Duration, Effect, Exit, Fiber, Layer, Queue, Schedule, Scope, Stream, Tracer } from "effect"
//   import { TestClock } from "effect/testing"
//   import { Money } from "@romacode/schema/money"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode, makeLocationNode } from "@romacode/util/effect/app-node"
//   import { filesystem } from "@romacode/util/effect/app-node-platform"
//   import { Database } from "@romacode/core/database/database"
//   import { Bus } from "@romacode/core/bus"
//   import { CodeModeAgents } from "@romacode/core/codemode/agents"
//   import { CodeModeCatalog } from "@romacode/core/codemode/catalog"
//   import { CodeModeJob } from "@romacode/core/codemode/job"
//   import { CodeModeTool } from "@romacode/core/codemode/tool"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FSUtil } from "@romacode/util/fs-util"
//   import { Global } from "@romacode/util/global"
//   import { Location } from "@romacode/core/location"
//   import { FileAccess } from "@romacode/core/file-access"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_shell_tool_test")
const sessionModel = Model.Ref.make({ id: Model.ID.make("test"), providerID: Provider.ID.make("test") })
const assertions: Permission.AssertInput[] = []
let denyAction: string | undefined
let afterPermission = (_input: Permission.AssertInput): Effect.Effect<void> => Effect.void

const permission = permissionLayer({
  assert: (input) =>
    Effect.sync(() => assertions.push(input)).pipe(
      Effect.andThen(Effect.suspend(() => afterPermission(input))),
      Effect.andThen(
        input.action === denyAction
          ? Effect.fail(
              new Permission.BlockedError({
                rules: [],
                permission: input.action,
                resources: input.resources,
              }),
            )
          : Effect.void,
      ),
    ),
})

const reset = () => {
  assertions.length = 0
  denyAction = undefined
  afterPermission = () => Effect.void
}

const executionNode = makeGlobalNode({
  service: SessionExecution.Service,
  layer: Layer.effect(
    SessionExecution.Service,
    Effect.gen(function* () {
      const bus = yield* Bus.Service
      const store = yield* SessionStore.Service
      const complete = Effect.fn("ShellTest.complete")(function* (id: Session.ID) {
        const session = yield* store.get(id)
        if (!session) return
        const assistantMessageID = SessionMessage.ID.create()
        yield* bus.publish(SessionEvent.Step.Started, {
          sessionID: id,
          assistantMessageID,
          agent: session.agent ?? Agent.ID.make("code"),
          model: sessionModel,
          started: 0,
        })
        yield* bus.publish(SessionEvent.Text.Started, {
          sessionID: id,
          assistantMessageID,
          ordinal: 0,
        })
        yield* bus.publish(SessionEvent.Text.Ended, {
          sessionID: id,
          assistantMessageID,
          ordinal: 0,
          text: "ok",
        })
        yield* bus.publish(SessionEvent.Step.Ended, {
          sessionID: id,
          assistantMessageID,
          finish: "stop",
          cost: Money.USD.zero,
          tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
        })
      })
      return SessionExecution.Service.of({
        active: Effect.succeed(new Set()),
        isActive: () => Effect.succeed(false),
        resume: complete,
        wake: () => Effect.void,
        interrupt: () => Effect.succeed(false),
        awaitIdle: (id) => complete(id).pipe(Effect.exit, Effect.asVoid),
      })
    }),
  ),
  deps: [Bus.node, SessionStore.node],
})

const shellPluginSupervisor = makeLocationNode({
  name: "test/shell-plugins",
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

const nodes = LayerNode.group([
  PersistentPty.node,
  Shell.daemonNode,
  Database.node,
  Bus.node,
  Job.node,
  Session.node,
  SessionExecution.node,
  LocationServiceMap.node,
  filesystem,
  FSUtil.node,
  Global.node,
])
const daemonReplacements = [
  SessionExecution.node.replace(executionNode),
  Permission.node.replace(permission),
  Global.node.replace(tempGlobalLayer),
  offlineModels,
] satisfies LayerNode.Replacements
// Most suites spawn commands from the server, so CI starts no daemon for them; `parity` runs a subset on both.
const replacements = [
  ...daemonReplacements,
  PersistentPty.node.replace(disabledPersistentPtyLayer),
] satisfies LayerNode.Replacements
const noFlagOverrides = Layer.succeed(Flag.Overrides, undefined)
const productionIt = testEffect(AppNodeBuilder.build(nodes, replacements).pipe(Layer.provide(noFlagOverrides)))
const shellLayer = AppNodeBuilder.build(nodes, [...replacements, PluginSupervisor.node.replace(shellPluginSupervisor)])
const it = testEffect(shellLayer.pipe(Layer.provideMerge(noFlagOverrides)))
const codeModeIt = testEffect(shellLayer.pipe(Layer.provide(Layer.succeed(Flag.Overrides, "full_codemode"))))
// On the real process daemon (when its binary is compatible; otherwise this falls back to spawning).
const daemonIt = testEffect(
  AppNodeBuilder.build(nodes, [...daemonReplacements, PluginSupervisor.node.replace(shellPluginSupervisor)]).pipe(
    Layer.provide(noFlagOverrides),
  ),
)
const parity = {
  live: (name: string, body: Parameters<typeof it.live>[1], options?: Parameters<typeof it.live>[2]) => {
    it.live(`${name} (spawned)`, body, options)
    daemonIt.live(`${name} (daemon)`, body, options)
  },
}
// On an in-process fake daemon, so daemon-only behavior is covered without the real binary.
let fake: Effect.Success<ReturnType<typeof fakeDaemon>> | undefined
const fakeDaemonIt = testEffect(
  AppNodeBuilder.build(nodes, [
    ...daemonReplacements,
    PluginSupervisor.node.replace(shellPluginSupervisor),
    PersistentPty.node.replace(
      makeGlobalNode({
        service: PersistentPty.Service,
        layer: Layer.unwrap(
          fakeDaemon().pipe(
            Effect.map((daemon) => {
              fake = daemon
              return PersistentPty.layerWith(daemon.options)
            }),
          ),
        ),
        deps: [Bus.node, Global.node],
      }),
    ),
  ]).pipe(Layer.provide(noFlagOverrides)),
)
const permissionIt = testEffect(
  AppNodeBuilder.build(LayerNode.group([nodes, PermissionSaved.node]), [
    SessionExecution.node.replace(executionNode),
    Global.node.replace(tempGlobalLayer),
    PluginSupervisor.node.replace(shellPluginSupervisor),
    PersistentPty.node.replace(disabledPersistentPtyLayer),
    offlineModels,
  ]).pipe(Layer.provide(noFlagOverrides)),
)

const call = (input: typeof ShellTool.Input.Type, id = "call-shell") => ({
  sessionID,
  ...toolIdentity,
  call: { type: "tool-call" as const, id, name: "shell", input },
})"#;
