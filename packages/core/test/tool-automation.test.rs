//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-automation.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, spyOn } from "bun:test"
//   import { DateTime, Effect, Layer, Stream } from "effect"
//   import { Agent } from "@romacode/core/agent"
//   import { Automation } from "@romacode/core/automation"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Config } from "@romacode/core/config"
//   import { Environment } from "@romacode/core/environment/index"
//   import { PermissionPolicy } from "@romacode/core/permission/policy"
//   import { Project } from "@romacode/core/project"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { Tool } from "@romacode/core/tool"
//   import { AutomationTools } from "@romacode/core/tool/plugin/automation"
//   import { Workspace } from "@romacode/core/workspace"
//   import { Document, Info } from "@romacode/schema/config"
//   import type { CommandDefinition } from "@romacode/plugin/effect/command"
//   import { testEffect } from "./lib/effect"
//   import { permissionLayer } from "./lib/permission"
//   import { codeModeListings, executeTool, registerToolPlugin, toolIdentity, toolNodeReplacements } from "./lib/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const sessionID = Session.ID.make("ses_automation_tool_test")
const otherSessionID = Session.ID.make("ses_automation_tool_other")
const projects: Record<string, Project.ID> = {
  [sessionID]: Project.ID.make("prj_one"),
  [otherSessionID]: Project.ID.make("prj_two"),
}
const now = DateTime.makeUnsafe("2026-10-27T13:00:00Z")
const names = [
  "automation_create",
  "automation_list",
  "automation_pause",
  "automation_resume",
  "automation_delete",
].map((name) => name.replace("automation_", "automation."))

const it = testEffect(AppNodeBuilder.build(Tool.node, toolNodeReplacements()))
/** The server's own environment, which the tool layer does not build on its own. */
const localEnvironment = Layer.succeed(
  Environment.Service,
  Environment.make(Environment.localID, Environment.makeMemoryDriver(), { local: true }),
)

/** An in-memory Automation service. The real one is covered in automation.test.ts; this exercises the tool layer. */
const memory = () => {
  const rows = new Map<Automation.ID, Automation.Info>()
  const config = { enabled: true }
  const find = (id: Automation.ID): Effect.Effect<Automation.Info, Automation.NotFoundError> => {
    const info = rows.get(id)
    return info ? Effect.succeed(info) : Effect.fail(new Automation.NotFoundError({ automationID: id }))
  }
  const update = (id: Automation.ID, status: Automation.Info["status"]) =>
    find(id).pipe(
      Effect.map((info) => {
        const next = { ...info, status }
        rows.set(id, next)
        return next
      }),
    )
  const service = Automation.Service.of({
    create: (input) =>
      Effect.sync(() => {
        const info: Automation.Info = {
          id: Automation.ID.make(`aut_${rows.size + 1}`),
          name: input.name,
          projectID: projects[input.sessionID!]!,
          sessionID: input.sessionID,
          directory: "/project",
          trigger: input.trigger,
          tz: "America/New_York",
          action:
            input.action.type === "prompt"
              ? { ...input.action, to: input.action.to ?? { session: input.sessionID! } }
              : input.action,
          status: "active",
          ...(input.trigger.type === "event" ? {} : { nextDueAt: DateTime.add(now, { minutes: 20 }) }),
          runCount: 0,
          time: { created: now, updated: now },
        }
        rows.set(info.id, info)
        return info
      }),
    list: (input) => Effect.sync(() => [...rows.values()].filter((info) => info.projectID === input?.projectID)),
    get: (id, options) =>
      find(id).pipe(
        Effect.filterOrFail(
          (info) => options?.projectID === undefined || info.projectID === options.projectID,
          () => new Automation.NotFoundError({ automationID: id }),
        ),
      ),
    pause: (id) => update(id, "paused"),
    resume: (id) => update(id, "active"),
    remove: (id) => find(id).pipe(Effect.map(() => void rows.delete(id))),
    enabled: () => Effect.sync(() => config.enabled),
    tick: Effect.void,
    run: Effect.never,
  })
  return { rows, config, service }
}

const sessions = Layer.succeed(Session.Service, {
  get: (id: Session.ID) =>
    Effect.succeed({ id, projectID: projects[id]!, location: { directory: AbsolutePath.make("/project") } }),
} as unknown as Session.Interface)

const setup = (automationsEnabled?: boolean) =>
  Effect.gen(function* () {
    const automations = memory()
    const commands: CommandDefinition[] = []
    const prompts: unknown[] = []
    yield* registerToolPlugin(AutomationTools.Plugin, {
      event: { subscribe: () => Stream.never },
      command: {
        list: () => Effect.die("unused command.list"),
        reload: () => Effect.void,
        transform: (callback) =>
          Effect.sync(() => {
            callback({ add: (definition) => commands.push(definition) })
            return { dispose: Effect.void }
          }),
      },
      session: { prompt: (input) => Effect.sync(() => prompts.push(input)).pipe(Effect.as(undefined as never)) },
    }).pipe(
      Effect.provide(
        Config.testLayer([new Document({ type: "document", info: new Info({ automations: automationsEnabled }) })]),
      ),
      Effect.provide(Layer.succeed(Automation.Service, automations.service)),
      Effect.provide(sessions),
      Effect.provide(permissionLayer({ assert: () => Effect.void })),
      Effect.provide(localEnvironment),
    )
    return { registry: yield* Tool.Service, ...automations, commands, prompts }
  })

/** Runs one Code Mode call, the way the model reaches these tools. */
const call = (registry: Tool.Interface, name: string, input: unknown, session = sessionID) =>
  executeTool(registry, {
    sessionID: session,
    ...toolIdentity,
    call: {
      type: "tool-call",
      id: `call-${name}`,
      name: "execute",
      input: { code: `return await tools.${name.replace("automation_", "automation.")}(${JSON.stringify(input)})` },
    },
  })
const run = (registry: Tool.Interface, name: string, input: unknown, session = sessionID) =>
  call(registry, name, input, session).pipe(
    Effect.map((result) => JSON.parse(result.content?.[0]?.type === "text" ? result.content[0].text : "")),
  )

/** Calls a tool directly, as a model does when Code Mode is denied, and returns the text it reads. */
const direct = (registry: Tool.Interface, name: string, input: unknown) =>
  registry.snapshot(PermissionPolicy.fromRules([{ action: "execute", resource: "*", effect: "deny" }])).pipe(
    Effect.flatMap((tools) =>
      tools.execute({
        sessionID,
        ...toolIdentity,
        call: { type: "tool-call", id: `call-direct-${name}`, name, input },
      }),
    ),
    Effect.map((result) => result.content?.map((part) => (part.type === "text" ? part.text : "")).join("")),
    Effect.orDie,
  )

const paths = (registry: Tool.Interface) =>
  registry
    .snapshot()
    .pipe(
      Effect.map((snapshot) =>
        snapshot.codeModeCatalog ? codeModeListings(snapshot.codeModeCatalog).map((tool) => tool"#;
