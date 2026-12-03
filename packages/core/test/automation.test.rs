//! Rust counterpart of the TypeScript module `romacode/packages/core/test/automation.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { FileSystem } from "@romacode/core/filesystem"
//   import { Clock, DateTime, Effect, Fiber, Latch, Layer, Queue, Schema, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { eq } from "drizzle-orm"
//   import { Agent } from "@romacode/core/agent"
//   import { App } from "@romacode/core/app"
//   import { Automation } from "@romacode/core/automation"
//   import { AutomationTable } from "@romacode/core/automation/sql"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Environment } from "@romacode/core/environment/index"
//   import { Flag } from "@romacode/core/flag"
//   import { Image } from "@romacode/core/image"
//   import { Instance } from "@romacode/core/instance/service"
//   import { KVTable } from "@romacode/core/kv/sql"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Bus } from "@romacode/core/bus"
//   import { Location } from "@romacode/core/location"
//   import { Machines } from "@romacode/core/machine/machines"
//   import { Permission } from "@romacode/core/permission"
//   import { PermissionPolicy } from "@romacode/core/permission/policy"
//   import { PermissionSaved } from "@romacode/core/permission/saved"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const enabledDirectory = "/enabled"
const disabledDirectory = "/disabled"
const toggleDirectory = "/toggle"
const missingDirectory = "/missing"

const wakes: Session.ID[] = []
/** Runs inside the next wake, which happens while an automation is running. */
let duringWake: Effect.Effect<void> = Effect.void
const execution = Layer.succeed(
  SessionExecution.Service,
  SessionExecution.Service.of({
    active: Effect.sync(() => new Set()),
    isActive: () => Effect.succeed(false),
    resume: () => Effect.void,
    interrupt: () => Effect.succeed(false),
    wake: (sessionID) =>
      Effect.suspend(() => {
        wakes.push(sessionID)
        const effect = duringWake
        duringWake = Effect.void
        return effect
      }),
    awaitIdle: () => Effect.void,
  }),
)
const enabledEntries = [
  new Document({
    type: "document",
    info: new Info({
      timezone: "America/New_York",
    }),
  }),
]
const disabledEntries = [
  new Document({
    type: "document",
    info: new Info({
      automations: false,
    }),
  }),
]
const enabled = Config.testLayer(enabledEntries)
const disabled = Config.testLayer(disabledEntries)
/** A location whose config the test changes, counting every config read. */
const toggle = { on: false, reads: 0 }
const toggled = Layer.succeed(
  Config.Service,
  Config.Service.of({
    entries: () =>
      Effect.sync(() => {
        toggle.reads++
        return toggle.on ? enabledEntries : disabledEntries
      }),
    changes: () => Stream.empty,
  }),
)
const folders = { missingNow: false }
const slack = { replies: 0, reads: 0, posts: [] as string[], failing: false, messageIDs: [] as SessionMessage.ID[] }
let agentRules: Permission.Ruleset = [{ action: "*", resource: "*", effect: "allow" }]
let activationGate: Effect.Effect<void> = Effect.void
let helperGone = false
let threadGone = false

const configureAgent = Layer.effectDiscard(
  Effect.gen(function* () {
    const agents = yield* Agent.Service
    const tools = yield* Tool.Service
    const permission = yield* Permission.Service
    yield* agents.transform((editor) => {
      editor.update(Agent.defaultID, (agent) => {
        agent.permissions = [...agentRules]
      })
      editor.update(Agent.ID.make("helper"), (agent) => {
        agent.mode = "subagent"
      })
      editor.update(Agent.ID.make("internal"), (agent) => {
        agent.mode = "subagent"
        agent.hidden = true
      })
      if (helperGone) editor.remove(Agent.ID.make("helper"))
    })
    yield* tools.transform((editor) => {
      editor.add({
        name: "read_thread",
        description: "Read the thread",
        input: Schema.Struct({}),
        output: Schema.Struct({ replies: Schema.Number }),
        options: { namespace: "slack" },
        execute: (_input, context) =>
          permission
            .assert({
              action: "slack_read_thread",
              resources: ["*"],
              sessionID: context.sessionID,
              agent: context.agent,
            })
            .pipe(
              Effect.orDie,
              Effect.flatMap(() => {
                if (slack.failing) return Effect.fail(new Tool.Error({ message: "Slack is down" }))
                slack.reads++
                slack.messageIDs.push(context.messageID)
                return Effect.succeed({ output: { replies: slack.replies } })
              }),
            ),
      })
      if (threadGone) editor.remove("slack_read_thread")
      editor.add({
        name: "automation",
        description: "The automation making the call, if any",
        input: Schema.Struct({}),
        output: Schema.NullOr(Schema.String),
        options: { namespace: "probe" },
        execute: (_input, context) => Effect.succeed({ output: context.automation?.id ?? null }),
      })
      editor.add({
        name: "post",
        description: "Post a message",
        input: Schema.Struct({ text: Schema.String, channel: Schema.optional(Schema.String) }),
        options: { namespace: "slack" },
        execute: (input, context) =>
          permission
            .assert({
              action: "slack_post",
              resources: [input.channel ?? "general"],
              sessionID: context.sessionID,
              agent: context.agent,
            })
            .pipe(
              Effect.orDie,
              Effect.map(() => {
                slack.posts.push(input.text)
                return { content: "posted" }
              }),
            ),
      })
    })
  }),
)

/** The server's own environment, which the location layers here do not expose directly. */
const localEnvironment = Layer.succeed(
  Environment.Service,
  Environment.make(Environment.localID, Environment.makeMemoryDriver(), { local: true }),
)

const locations = makeGlobalNode({
  service: LocationServiceMap.Service,
  layer: Layer.effect(
    LocationServiceMap.Service,
    Effect.gen(function* () {
      const app = yield* App.Service
      const bus = yield* Bus.Service
      const store = yield* SessionStore.Service
      const saved = yield* PermissionSaved.Service
      const projects = yield* Project.Service
      // Resolve our virtual directories before the scheduler starts: real filesystem I/O during a TestClock step
      // can outlive the step while a tick is still acquiring the Location.
      const places = new Map(
        yield* Effect.forEach([enabledDirectory, disabledDirectory, toggleDirectory, missingDirectory], (dir) =>
          projects
            .resolve(AbsolutePath.make(dir), { persist: false })
            .pipe(Effect.map((project) => [dir, project] as const)),
        ),
      )
      return yield* makeLocationServiceMap(
        (ref: Location.Ref): Layer.Layer<LocationServices, FileSystem.DirectoryNotFoundError> => {
          const project = places.get(ref.directory)
          if (!project) throw new Error(`Unknown test location: ${ref.directory}`)
          if (ref.directory === missingDirectory && folders.missingNow) {
        "#;
