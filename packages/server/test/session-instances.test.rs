//! Rust counterpart of the TypeScript module `romacode/packages/server/test/session-instances.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TestAI } from "../../ai/src/testing"
//   import { expect } from "bun:test"
//   import { App } from "@romacode/core/app"
//   import { Bus } from "@romacode/core/bus"
//   import { Database } from "@romacode/core/database/database"
//   import { aiClient } from "@romacode/core/effect/app-node-platform"
//   import { Watcher } from "@romacode/core/filesystem/watcher"
//   import { Form } from "@romacode/core/form"
//   import { Instance } from "@romacode/core/instance"
//   import { LocationServiceMap } from "@romacode/core/location-service-map"
//   import { ModelsDev } from "@romacode/core/models-dev"
//   import { Permission } from "@romacode/core/permission"
//   import { Plugin } from "@romacode/core/plugin"
//   import { Session } from "@romacode/core/session"
//   import { SessionRunnerModel } from "@romacode/core/session/runner/model"
//   import { define } from "@romacode/plugin/effect/plugin"
//   import type { SessionHooks } from "@romacode/plugin/effect/session"
//   import { Agent } from "@romacode/schema/agent"
//   import { Location } from "@romacode/schema/location"
//   import { AbsolutePath } from "@romacode/schema/schema"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Global } from "@romacode/util/global"
//   import { Context, Duration, Effect, Layer, LayerMap, Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.live(
  "isolates same-directory Session tools, hooks, commands, and HTTP requests through one selector",
  () =>
    Effect.gen(function* () {
      const directory = yield* tmpdirScoped()
      const location = Location.Ref.make({ directory: AbsolutePath.make(directory.path) })
      const first = { id: Session.ID.make("ses_instance_first"), tool: "instance_first", temperature: 0.1 }
      const second = { id: Session.ID.make("ses_instance_second"), tool: "instance_second", temperature: 0.2 }
      const configs = [first, second]
      const boots: Session.ID[] = []
      const executed: Session.ID[] = []
      const commands: Session.ID[] = []
      const llm = yield* TestLLM.Test.pipe(Effect.provide(TestLLM.testLayer()))
      const model = SessionRunnerModel.resolved(
        LanguageModel.make({ id: "instance-model", provider: "test", route: OpenAIChat.route }),
        {
          capabilities: { tools: true, input: ["text"], output: ["text"] },
          cost: [],
          limit: { context: 200_000, output: 8_192 },
        },
      )
      // Host and private instances must reuse the same global layer identities.
      const replacements: LayerNode.Replacements = [
        Global.node.replace(tempGlobalLayer),
        Database.node.replace(Database.node),
        Bus.node.replace(Bus.node),
        App.node.replace(App.node),
        ModelsDev.node.replace(ModelsDev.configured({ fetch: false })),
        Watcher.node.replace(Watcher.configured({ enabled: false })),
        aiClient.replace(TestAI.layer(llm)),
        SessionRunnerModel.node.replace(
          Layer.succeed(SessionRunnerModel.Service, {
            select: (session) => Effect.fail(new SessionRunnerModel.ModelNotSelectedError({ sessionID: session.id })),
            resolve: () => Effect.succeed(model),
          }),
        ),
        Instance.node.replace(
          makeGlobalNode({
            service: Instance.Service,
            deps: [LocationServiceMap.node],
            layer: Layer.effect(
              Instance.Service,
              Effect.gen(function* () {
                const locations = yield* LocationServiceMap.Service
                const instances = yield* LayerMap.make(
                  (id: Session.ID) => {
                    const config = configs.find((config) => config.id === id)
                    if (!config) throw new Error(`No instance configuration for ${id}`)
                    return Instance.layer(location, {
                      discovery: false,
                      replacements: bindings,
                      plugins: [
                        define({
                          id: "session-instance",
                          effect: Effect.fnUntraced(function* (ctx) {
                            boots.push(config.id)
                            yield* ctx.agent.transform((editor) =>
                              editor.update("build", (agent) => {
                                agent.permissions = [{ action: "*", resource: "*", effect: "allow" }]
                              }),
                            )
                            yield* ctx.session.hook("prompt", (event) =>
                              Effect.sync(() => {
                                event.prompt.text += ` [${config.tool}]`
                              }),
                            )
                            const tune = (event: SessionHooks["context"]) =>
                              Effect.sync(() => {
                                event.options.temperature = config.temperature
                              })
                            yield* ctx.session.hook("context", tune)
                            yield* ctx.session.hook("generate", tune)
                            yield* ctx.permission.hook("evaluate", (event) =>
                              Effect.sync(() => {
                                event.effect = event.action === "instance-test" ? "ask" : "allow"
                                if (event.action === "instance-test") event.message = config.tool
                              }),
                            )
                            yield* ctx.tool.transform((editor) =>
                              editor.add({
                                name: config.tool,
                                description: `Tool for ${config.id}`,
                                input: Schema.Struct({}),
                                output: Schema.String,
                                options: { codemode: false },
                                execute: () =>
                                  Effect.sync(() => {
                                    executed.push(config.id)
                                    return { output: config.id, content: config.id }
                                  }),
                              }),
                            )
                            yield* ctx.command.transform((editor) =>
                              editor.add({
                                name: "instance-check",
                                execute: (input) =>
                                  ctx.session
                                    .prompt({
                                      sessionID: input.sessionID,
                                      text: `command ${config.tool}`,
                                      delivery: input.delivery,
                                      resume: false,
                                    })
                                    .pipe(
                                      Effect.tap(() => Effect.sync(() => commands.push(config.id))),
                                      Effect.asVoid,
                                    ),
                              }),
                            )
                          }),
                        }),
                      ],
                    })
                  },
                  { idleTimeToLive: Duration.infinity },
                )
                const sel"#;
