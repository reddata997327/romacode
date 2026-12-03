//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/promise-tool-cancel.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { ai, LanguageModel, StreamEvent } from "@romacode/ai/effect"
//   import { OpenAIChat } from "@romacode/ai/protocols/openai-chat"
//   import { TestLLM } from "@romacode/ai/testing"
//   import { Agent } from "@romacode/core/agent"
//   import { Bus } from "@romacode/core/bus"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Location } from "@romacode/core/location"
//   import { Plugin } from "@romacode/core/plugin"
//   import { PluginHooks } from "@romacode/core/plugin/hooks"
//   import { PluginHost } from "@romacode/core/plugin/host"
//   import { PluginPromise } from "@romacode/core/plugin/promise"
//   import { Session } from "@romacode/core/session"
//   import { SessionEvent } from "@romacode/core/session/event"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionRunnerModel } from "@romacode/core/session/runner/model"
//   import { SessionStep } from "@romacode/core/session/runner/step"
//   import { Snapshot } from "@romacode/core/snapshot"
//   import { Tool } from "@romacode/core/tool"
//   import { ToolOutput } from "@romacode/core/tool-output"
//   import { Deferred, Effect, Exit, Fiber, Layer } from "effect"
//   import { TestClock } from "effect/testing"
//   import { testEffect } from "../lib/effect"
//   import { PluginTestLayer } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.merge(PluginTestLayer, TestLLM.testLayer()))

const model = SessionRunnerModel.resolved(
  LanguageModel.make({ id: "test-model", provider: "test", route: OpenAIChat.route }),
  {
    capabilities: { tools: true, input: ["text"], output: ["text"] },
    limit: { context: 100_000, output: 1_000 },
    cost: [],
  },
)

const empty = { type: "object", properties: {}, additionalProperties: false } as const

// Registers the promise tools the tests call. Each reports the signal it was given through `started`.
const register = Effect.fn(function* (started: Deferred.Deferred<AbortSignal | undefined>) {
  const plugins = yield* Plugin.Service
  const report = (signal: AbortSignal | undefined) => Effect.runSync(Deferred.succeed(started, signal))
  yield* PluginPromise.fromPromise({
    id: "stoppable-tools",
    async setup(context) {
      await context.tool.transform((editor) => {
        editor.add({
          name: "listens",
          description: "Rejects once stopped",
          input: empty,
          options: { codemode: false },
          execute: (_input, context) =>
            new Promise<never>((_resolve, reject) => {
              const signal = context.signal
              signal.addEventListener("abort", () => reject(new Error("stopped with partial work")), { once: true })
              report(signal)
            }),
        })
        editor.add({
          name: "resolves",
          description: "Resolves with what it has once stopped",
          input: empty,
          options: { codemode: false },
          execute: (_input, context) =>
            new Promise<{ content: string }>((resolve) => {
              const signal = context.signal
              signal.addEventListener("abort", () => resolve({ content: "partial result" }), { once: true })
              report(signal)
            }),
        })
        editor.add({
          name: "deaf",
          description: "Never reads its signal",
          input: empty,
          options: { codemode: false },
          execute: () =>
            new Promise<never>(() => {
              report(undefined)
            }),
        })
        editor.add({
          name: "ignores",
          description: "Reads its signal but never settles",
          input: empty,
          options: { codemode: false },
          execute: (_input, context) =>
            new Promise<never>(() => {
              report(context.signal)
            }),
        })
        editor.add({
          name: "nested",
          description: "Called from CodeMode; reads its signal",
          input: empty,
          execute: (_input, context) =>
            new Promise<never>((_resolve, reject) => {
              const signal = context.signal
              signal.addEventListener("abort", () => reject(new Error("nested stopped")), { once: true })
              report(signal)
            }),
        })
      })
    },
  }).effect(yield* PluginHost.make(plugins, "test"))
})

// Runs one step calling `call`, stops it once the tool started (as the user, or as a server shutdown), and returns
// how its call ended.
const stop = Effect.fn(function* (
  call: StreamEvent,
  reason: "user" | "shutdown",
  afterInterrupt: (interrupting: Fiber.Fiber<void>) => Effect.Effect<void> = () => Effect.void,
) {
  const llm = yield* TestLLM.Test
  const tools = yield* Tool.Service
  const bus = yield* Bus.Service
  const sessions = yield* Session.Service
  const started = yield* Deferred.make<AbortSignal | undefined>()
  yield* register(started)
  const failures: SessionEvent.Tool.Failed["data"][] = []
  const successes: SessionEvent.Tool.Success["data"][] = []
  yield* bus.listen((event) =>
    Effect.sync(() => {
      if (event.type === SessionEvent.Tool.Failed.type) failures.push(event.data as SessionEvent.Tool.Failed["data"])
      if (event.type === SessionEvent.Tool.Success.type) successes.push(event.data as SessionEvent.Tool.Success["data"])
    }),
  )
  const steps = yield* SessionStep.make.pipe(
    Effect.provide(
      Layer.mock(Snapshot.Service)({
        capture: () => Effect.succeed(undefined),
        files: () => Effect.succeed([]),
      }),
    ),
    Effect.provide(AppNodeBuilder.build(ToolOutput.node)),
  )
  yield* llm.push(TestLLM.complete({ reason: "tool-calls", usage: { inputTokens: 1, outputTokens: 1 } }, call))
  const snapshot = yield* tools.snapshot()
  const location = yield* Location.Service
  const session = yield* sessions.create({
    location: Location.Ref.make({ directory: location.directory, workspaceID: location.workspaceID }),
  })
  const attempt = yield* steps
    .attempt({
      isLocationClosed: () => false,
      interruption: () => reason,
      sessionID: session.id,
      assistantMessageID: SessionMessage.ID.create(),
      agent: Agent.defaultID,
      model,
      prepared: {
        retry: () => Effect.void,
        request: ai.request({ model: model.model, prompt: "Run a tool" }),
        options: {},
        executeTool: (input) => snapshot.execute(input),
      },
      retry: () => Effect.succeed({ retry: false }),
      recoverContinuation: true,
      recoverOverflow: Effect.succeed(false),
    })
    .pipe(Effect.forkChild({ startImmediately: true }))
  const signal = yield* Deferred.await(started)
  const startedAt = Date.now()
  const interrupting = yield* Fiber.interrupt(attempt).pipe(Effect.forkChild({ startImmediately: true }))
  yield* afterInterrupt(interrupting)
  yield* Fiber.join(interrupting)
  return {
    exit: yield* Fiber.await(attempt),
    elapsed: Date.now() - startedAt,
    failures,
    successes,
    requests: (yield* llm.requests()).length,
    signal,
  }
})

const generic = { type: "aborted", message: "Tool execution interrupted" }

describe("Promise tool cooperative stop", () => {
  it.live("reports the error of a tool that read its signal and gave up when the user stopped it", () =>
    Effect.gen(function* () {
      const hooks = yield* PluginHooks.Service
      con"#;
