//! Rust counterpart of the TypeScript module `romacode/packages/core/test/codemode-agents-e2e.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import path from "path"
//   import { AI, AIError, InvalidRequestError, LanguageModel } from "@romacode/ai/effect"
//   import type { LLMRequest } from "@romacode/ai/effect"
//   import { OpenAIChat } from "@romacode/ai/protocols"
//   import { TestLLM } from "@romacode/ai/testing"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { CodeModeAgents } from "@romacode/core/codemode/agents"
//   import { Config } from "@romacode/core/config"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { LayerNodePlatform } from "@romacode/core/effect/app-node-platform"
//   import { Environment } from "@romacode/core/environment/index"
//   import { FileAccess } from "@romacode/core/file-access"
//   import { Flag } from "@romacode/core/flag"
//   import { Job } from "@romacode/core/job"
//   import { KV } from "@romacode/core/kv"
//   import { Location } from "@romacode/core/location"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { Model } from "@romacode/core/model"
//   import { Permission } from "@romacode/core/permission"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const e2e = testEffect(Layer.empty)

const pluginSupervisor = (captured: Ref.Ref<CodeModeAgents.Implementation | undefined>) =>
  makeLocationNode({
    name: "test/codemode-agents-plugins",
    layer: Layer.effectDiscard(
      Effect.gen(function* () {
        const hooks = yield* PluginHooks.Service
        const registry = yield* CodeModeAgents.Service
        yield* registerToolPlugin(CodeModeAgentsPlugin.Plugin, {
          session: { hook: (name, callback, options) => hooks.register("session", name, callback, options) },
        })
        // Kept for tests that drive the registered implementation directly.
        yield* Ref.set(captured, yield* registry.current)
      }),
    ),
    deps: [
      Agent.node,
      CodeModeAgents.node,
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
      Skill.node,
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

// Each agent gets a model named after it, so a responder can answer the parent and its children apart.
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

type Response = TestLLM.Response

const script = (responses: Record<string, ReadonlyArray<Response>>) => {
  const queues = new Map(Object.entries(responses).map(([agent, queue]) => [agent, [...queue]]))
  return (request: { readonly model: { readonly id: string } }) =>
    queues.get(request.model.id)?.shift() ?? TestLLM.text("unexpected request", "unexpected")
}

const harness = Effect.fnUntraced(function* () {
  const dir = yield* tmpdirScoped()
  yield* Effect.promise(() =>
    Bun.write(path.join(dir.path, "romacode.json"), JSON.stringify({ experimental: { codemode_agents: true } })),
  )
  const location = Location.Ref.make({ directory: AbsolutePath.make(dir.path) })
  const captured = yield* Ref.make<CodeModeAgents.Implementation | undefined>(undefined)
  const scope = yield* Effect.scope
  const global = yield* Layer.buildWithScope(tempGlobalLayer, scope)
  const llmContext = yield* Layer.buildWithScope(
    TestLLM.testLayer({ fallback: TestLLM.text("fallback", "fallback") }),
    scope,
  )
  const context = yield* Layer.buildWithScope(
    AppNodeBuilder.build(nodes, [
      Database.node.replace(Database.configured({ path: ":memory:" })),
      Global.node.replace(Layer.succeedContext(global)),
      offlineModels,
      PluginSupervisor.node.replace(pluginSupervisor(captured)),
      LayerNodePlatform.aiClient.replace(Layer.succeedContext(llmContext as Context.Context<AI.Service>)),
      SessionRunnerModel.node.replace(modelLayer),
    ]),
    scope,
  )
  const locations = Context.get(context, LocationServiceMap.Service)
  yield* Plugin.Service.use((plugins) => plugins.awaitActivation).pipe(Effect.provide(locations.get(location)))
  yield* Agent.Service.use((agents) =>
    agents.transform((editor) => {
      editor.update(Agent.ID.make("build"), (agent) => {
        agent.permissions.push({ action: "*", resource: "*", effect: "allow" })
      })
      editor.update(Agent.ID.make("reviewer"), (agent) => {
        agent.mode = "subagent"
        agent.permissions.push({ action: "*", resource: "*", effect: "allow" })
      })
      editor.update(Agent.ID.make("readonly"), (agent) => {
        agent.mode = "subagent"
        agent.permissions.push({ action: "*", resource: "*", effect: "deny" })
      })
    }),
  ).pipe(Effect.provide(locations.get(location)))
  const sessions = Context.get(context, Session.Service)
  const jobs = Context.get(context, Job.Service)
  const execution = Context.get(context, SessionExecution.Service)
  const parent = yield* sessions.create({
    location,
    model: Model.Ref.make({ id: Model.ID.make("build"), providerID: Provider.ID.make("test") }),
  })
  const llm = Context.get(llmContext, TestLLM.Test)
  // Runs `code` as the parent's execute call and returns what the script returned, as the model reads it.
  const run = (code: string, responses: Record<string, ReadonlyArray<Response>>) =>
    Effect.gen(function* () {
      yield* llm.serve(
        script({
          ...responses,
          build: [
            TestLLM.toolCall("call-execute", "execute", { code }),
            ...(responses.build ?? []),
            TestLLM.text("done", "done"),
          ],
        }),
      )
      yield* sessions.prompt({ sessionID: parent.id, text: "Run the script" })
      yield* sessions.wait(parent.id)
      const part = (yield* sessions.context(parent.id))
        .flatMap((message) => (message.type === "assistant" ? message.content : []))
        .find((item) => item.type === "tool" && item.id === "call-execute")
      if (part?.type !== "tool" || part.state.status !== "completed")
        throw new Error(`execute did not complete: ${JSON.stringify(part)}`)
      return part.state.content.flatMap((item) => (item.type === "text" ? [item.text] : [])).join("\n")
    })
  const store = Context.get(context, SessionStore.Service)
  const restart = Context.get(context, SessionRestart.Service)
  const implementation = yield* Ref.get(captured)
  return { sessions, parent, llm, run, store, restart, implementation, jobs, ex"#;
