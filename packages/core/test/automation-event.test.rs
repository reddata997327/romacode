//! Rust counterpart of the TypeScript module `romacode/packages/core/test/automation-event.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Automation } from "@romacode/core/automation"
//   import { AutomationTable } from "@romacode/core/automation/sql"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { LocationLifecycle } from "@romacode/core/location-lifecycle"
//   import { LocationActivity } from "@romacode/core/location-activity"
//   import { Mcp } from "@romacode/core/mcp/index"
//   import { McpClient } from "@romacode/core/mcp/client"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"
//   import { PluginSupervisor } from "@romacode/core/plugin/supervisor"
//   import { Session } from "@romacode/core/session"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionProjector } from "@romacode/core/session/projector"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { Permission } from "@romacode/core/permission"
//   import { SessionInboxTable, SessionTable } from "@romacode/core/session/sql"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { Tool } from "@romacode/schema/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const wakes: Session.ID[] = []
const Wake = Context.Reference<Effect.Effect<void>>("test/automation/wake", { defaultValue: () => Effect.void })
let current: () => McpClient.Events | undefined = () => undefined
const it = testEffect(
  AppNodeBuilder.build(
    LayerNode.group([
      Automation.node,
      Database.node,
      LocationActivity.node,
      LocationServiceMap.node,
      Session.node,
      SessionProjector.node,
    ]),
    [
      Bus.node.replace(Bus.configured({ persist: true })),
      offlineModels,
      PluginSupervisor.node.replace(Layer.empty),
      Mcp.node.replace(
        Layer.mock(Mcp.Service, {
          events: (name) => Effect.sync(() => (name === "ci" ? current() : undefined)),
          follow: (server, input) =>
            Mcp.followEvents(
              Mcp.ServerName.make(server),
              input,
              Effect.suspend(() => {
                const events = current()
                return events ? Effect.succeed(events) : Effect.fail(new Error("not connected"))
              }),
            ),
          tools: () => Effect.succeed([]),
          awaitStartup: () => Effect.void,
        }),
      ),
      Config.node.replace(
        Config.testLayer([
          new Document({
            type: "document",
            info: new Info({
              experimental: new ConfigExperimental.Info({
                location_idle_timeout: Duration.seconds(1),
              }),
            }),
          }),
        ]),
      ),
      Plugin.node.replace(Layer.mock(Plugin.Service, { awaitActivation: Effect.void })),
      SessionExecution.node.replace(
        Layer.mock(SessionExecution.Service, {
          active: Effect.succeed(new Set<Session.ID>()),
          wake: (id) =>
            Effect.sync(() => {
              wakes.push(id)
            }).pipe(Effect.andThen(Wake), Effect.flatten),
        }),
      ),
    ],
  ),
)

const sessionID = Session.ID.make("ses_build_owner")
const invocation = Permission.invocation({
  sessionID,
  agent: Agent.defaultID,
  messageID: SessionMessage.ID.make("msg_event_test"),
  id: Tool.CallID.make("create"),
})
const trigger = {
  type: "event",
  server: "ci",
  event: "build.changed",
  args: { build: 7 },
} as const
const request = {
  name: "Watch build",
  trigger,
  action: {
    type: "code",
    code: `
  const { id, timestamp, data } = input.event
  if (data.status === "pending") return { state: { first: id } }
  const prompt = input.state.first + " then " + id + " at " + timestamp
  return { state: data.status, done: true, send: data.status === "success" ? { prompt } : { prompt, to: { subagent: "helper" } } }
`,
  },
} as const
const timestamp = "2026-11-10T00:00:00Z"
const types = [
  {
    name: "build.changed",
    delivery: ["push"],
    inputSchema: {
      type: "object",
      properties: { build: { type: "integer" } },
      required: ["build"],
      additionalProperties: false,
    },
    payloadSchema: {
      type: "object",
      properties: { status: { type: "string" } },
      required: ["status"],
    },
  },
  { name: "poll.only", delivery: ["poll"], inputSchema: {}, payloadSchema: {} },
]

const connect = Effect.fnUntraced(function* (directory: string) {
  const producer = yield* eventProducer(types)
  const connection = yield* McpClient.connect({
    server: "ci",
    target: { type: "attached", transport: producer.client, protocol: "2026-07-28" },
    directory,
    events: true,
  }).pipe(Effect.provide(hostEnvironmentLayer))
  current = () => connection.events
  return {
    ...producer,
    event: (stream: string | number, id: string, status: string) =>
      producer.notify("event", stream, {
        eventId: id,
        timestamp,
        name: "build.changed",
        data: { status },
        cursor: id,
      }),
  }
})

const setup = Effect.fnUntraced(function* () {
  wakes.length = 0
  const sessions = yield* Session.Service
  const location = {
    directory: AbsolutePath.make((yield* tmpdirScoped()).path),
  }
  yield* sessions.create({
    id: sessionID,
    location,
    permissions: [{ action: "*", resource: "*", effect: "allow" }],
  })
  const locations = yield* LocationServiceMap.Service
  yield* Effect.gen(function* () {
    const agents = yield* Agent.Service
    yield* agents.transform((editor) => {
      editor.update(Agent.defaultID, (agent) => {
        agent.mode = "primary"
      })
      editor.update(Agent.ID.make("helper"), (agent) => {
        agent.mode = "subagent"
      })
    })
  }).pipe(Effect.provide(locations.get(LocationServiceMap.canonical(location))))
  const automations = yield* Automation.Service
  return {
    ...(yield* connect(location.directory)),
    automations,
    location,
    sessions,
    create: (overrides?: Partial<Automation.Request>) =>
      automations.create({ ...request, ...overrides, sessionID }, invocation),
    start: automations.run.pipe(Effect.forkScoped({ startImmediately: true })),
    // Wait for durable results of a push without advancing the scheduler's clock.
    settled: (id: Automation.ID, until: (row: Automation.Info) => boolean) =>
      automations
        .get(id)
        .pipe(
          Effect.repeat({ until, schedule: Schedule.spaced("2 millis") }),
          Effect.timeout("5 seconds"),
          TestClock.withLive,
        ),
  }
})

for (const terminal of ["success", "failure"]) {
  it.effect(`pushes pending then ${terminal} through one automation, with no timer or tool poll`, () =>
    Effect.gen(function* () {
      const { automations, methods, opened, cancelled, event, settled } = yield* setup()
      const input = Schema.decodeUnknownSync(Automation.Request)(request)
      const info = yield* automations.create({ ...input, sessionID }, invocation)
      yield* automations.run.pipe(Effect.forkScoped({ startImmediately: true }))
      const stream = yield* opened
      expect(stream.params).toMatchObject({
        name: "build.changed",
        arguments: { build: 7 },
      })
      yield*"#;
