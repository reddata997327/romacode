//! Rust counterpart of the TypeScript module `romacode/packages/core/test/subagent-idle-e2e.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import path from "path"
//   import { sql } from "drizzle-orm"
//   import { AI, LanguageModel } from "@romacode/ai/effect"
//   import { OpenAIChat } from "@romacode/ai/protocols"
//   import { TestLLM } from "@romacode/ai/testing"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNodePlatform } from "@romacode/core/effect/app-node-platform"
//   import { Job } from "@romacode/core/job"
//   import { JobTable } from "@romacode/core/job/sql"
//   import { KV } from "@romacode/core/kv"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginSupervisor } from "@romacode/core/plugin/supervisor"
//   import { Provider } from "@romacode/core/provider"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionExecution } from "@romacode/core/session/execution"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionRestart } from "@romacode/core/session/execution/restart"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const e2e = testEffect(Layer.empty)

const pluginSupervisor = makeLocationNode({
  name: "test/subagent-idle-plugins",
  layer: Layer.effectDiscard(
    Effect.gen(function* () {
      const hooks = yield* PluginHooks.Service
      yield* registerToolPlugin(SubagentTool.Plugin, {}, (name, callback) => hooks.register("tool", name, callback))
      yield* registerToolPlugin(ShellTool.Plugin)
    }),
  ),
  deps: [
    Agent.node,
    Config.node,
    Environment.node,
    FileAccess.node,
    Flag.node,
    Job.node,
    Location.node,
    Model.node,
    Permission.node,
    PluginHooks.node,
    Session.node,
    Shell.node,
    ShellSelect.node,
    Bus.node,
    SubagentJob.node,
    Tool.node,
  ],
})

const nodes = LayerNode.group([
  Database.node,
  Bus.node,
  Job.node,
  Session.node,
  SessionExecution.node,
  SessionRestart.node,
  LocationServiceMap.node,
  SessionStore.node,
  KV.node,
])

const modelLayer = Layer.succeed(
  SessionRunnerModel.Service,
  SessionRunnerModel.Service.of({
    select: (session) => Effect.fail(new SessionRunnerModel.ModelNotSelectedError({ sessionID: session.id })),
    resolve: (_session, _available, request) =>
      Effect.succeed(
        SessionRunnerModel.resolved(
          LanguageModel.make({ id: request.agent, provider: "test", route: OpenAIChat.route }),
          {
            capabilities: { tools: true, input: ["text"], output: ["text"] },
            cost: [],
            limit: { context: 200_000, output: 32_000 },
          },
        ),
      ),
  }),
)

const llmLayer = TestLLM.testLayer({ fallback: TestLLM.text("parent ack", "parent-ack") })

/** Dies on the first synthetic admission, as if the process died after the child's terminal commit. */
const crashInbox = (crashed: Deferred.Deferred<void>) =>
  makeGlobalNode({
    service: SessionInbox.Service,
    layer: Layer.effect(
      SessionInbox.Service,
      (SessionInbox.make() as unknown as Effect.Effect<SessionInbox.Interface>).pipe(
        Effect.map((inner) => {
          // Capture the original method before overriding the same object; calling `inner.admit`
          // from the wrapper would recurse into itself.
          const original = inner.admit
          const fired = Ref.makeUnsafe(false)
          const admit = (request: {
            readonly id: SessionMessage.ID
            readonly sessionID: Session.ID
            readonly item: SessionInbox.Item
          }) =>
            Effect.gen(function* () {
              if (request.item.type === "synthetic" && !(yield* Ref.get(fired))) {
                yield* Ref.set(fired, true)
                yield* Deferred.succeed(crashed, undefined)
                return yield* Effect.die(new Error("simulated crash before subagent report delivery"))
              }
              return yield* original(request)
            })
          return Object.assign(inner, { admit })
        }),
      ),
    ),
    deps: [Database.node, Bus.node],
  })

type InboxNode = ReturnType<typeof crashInbox>

// Keep the SQLite image at acknowledgement, before the caller can ring the parent's doorbell.
const snapshotOnAck = (file: string) =>
  makeGlobalNode({
    service: Job.Service,
    deps: [Database.node],
    layer: Layer.effect(
      Job.Service,
      Effect.gen(function* () {
        const jobs = yield* Job.make
        const database = yield* Database.Service
        return Job.Service.of({
          ...jobs,
          completeBackground: (...args) =>
            jobs
              .completeBackground(...args)
              .pipe(Effect.andThen(database.db.run(sql`VACUUM INTO ${file}`).pipe(Effect.orDie)), Effect.asVoid),
        })
      }),
    ),
  })

type Response = ReturnType<typeof TestLLM.text>

const script = (responses: Record<string, ReadonlyArray<Response>>) => {
  const queues = new Map(Object.entries(responses).map(([agent, queue]) => [agent, [...queue]]))
  return (request: { readonly model: { readonly id: string } }) => {
    const next = queues.get(request.model.id)?.shift()
    if (next) return next
    return TestLLM.text("unexpected request", "unexpected")
  }
}

const boot = (
  scope: Scope.Scope,
  input: {
    readonly database: string
    readonly global: Context.Context<Global.Service>
    readonly llm: Context.Context<AI.Service>
    readonly inbox?: InboxNode
    readonly snapshotOnAck?: string
  },
) =>
  Effect.gen(function* () {
    const context = yield* Layer.buildWithScope(
      AppNodeBuilder.build(nodes, [
        Database.node.replace(Database.configured({ path: input.database })),
        Global.node.replace(Layer.succeedContext(input.global)),
        offlineModels,
        PluginSupervisor.node.replace(pluginSupervisor),
        LayerNodePlatform.aiClient.replace(Layer.succeedContext(input.llm)),
        SessionRunnerModel.node.replace(modelLayer),
        ...(input.inbox ? [SessionInbox.node.replace(input.inbox)] : []),
        ...(input.snapshotOnAck ? [Job.node.replace(snapshotOnAck(input.snapshotOnAck))] : []),
      ]),
      scope,
    )
    return {
      context,
      sessions: Context.get(context, Session.Service),
      execution: Context.get(context, SessionExecution.Service),
      jobs: Context.get(context, Job.Service),
      restart: Context.get(context, SessionRestart.Service),
      database: Context.get(context, Database.Service),
      store: Context.get(context, SessionStore.Service),
      locations: Context.get(context, LocationServiceMap.Service),
    }
  })

type HarnessInput = {
  readonly snapshotOnAck?: string
  readonly config?: Record<string, unknown>
  readonly database?: string
  readonly inbox?: InboxNode
}

const setup = Effect.fnUntraced(function* (input?: HarnessInput) {
  const dir = yield* tmpdirScoped()
  if (input?.config)
    yield* Effect.promise(() => Bun.write(path.join(dir.path, "romacode.json"), JSON.stringify(input.config)))
  const location = Location.Ref.make({ directory: AbsolutePath.make(dir.path) })
  const global = yield* Layer.buildWi"#;
