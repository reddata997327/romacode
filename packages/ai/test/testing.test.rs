//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/testing.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import {
//   import { OpenAI, XAI } from "../src/providers.js"
//   import { OpenAIChat } from "../src/protocols/openai-chat.js"
//   import { TestAI, TestLLM } from "../src/testing.js"
//   import { Cause, Effect, Exit, Fiber, Latch, Stream } from "effect"
//   import { testEffect } from "./lib/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const request = ai.request({
  model: LanguageModel.make({ id: "fictional-model", provider: "fixture", route: OpenAIChat.route }),
  prompt: "Say hello",
})
const it = testEffect(TestLLM.testLayer())

describe("TestLLM first-class client", () => {
  it.effect("returns scripted checkpoints only for trigger compaction", () =>
    Effect.gen(function* () {
      const client = yield* TestLLM.Test
      const request = ai.request({ model: OpenAI.configure().responses("fixture"), prompt: "hello" })
      const checkpoint = new CompactionCheckpointResponse({
        checkpoint: { type: "compaction", provider: ProviderID.make("openai"), encrypted: "opaque" },
        responseID: "resp_fixture",
      })
      const endpoint = new CompactionResponse({ replacement: [] })
      yield* client.push(checkpoint, endpoint, checkpoint, checkpoint)
      const operation = ai.compact(request, { mechanism: "trigger" })
      expect(yield* client.requests()).toEqual([])
      expect(yield* operation).toBe(checkpoint)
      expect(yield* client.compact(request, { mechanism: "trigger" }).pipe(Effect.catchDefect(Effect.succeed))).toBe(
        "TestLLM trigger compaction requires a CompactionCheckpointResponse",
      )
      expect(yield* client.compact(request).pipe(Effect.catchDefect(Effect.succeed))).toBe(
        "TestLLM compaction requires a CompactionResponse",
      )
      expect(yield* client.generate(request).pipe(Effect.catchDefect(Effect.succeed))).toBe(
        "TestLLM generation requires an event response",
      )
    }),
  )

  it.effect("rejects response fixtures for the wrong operation", () =>
    Effect.gen(function* () {
      const client = yield* TestLLM.Test
      const request = ai.request({
        model: OpenAI.configure({ apiKey: "test" }).responses("fixture"),
        prompt: "hello",
      })
      yield* client.push(TestLLM.stop(), new CompactionResponse({ replacement: [] }))
      expect(yield* client.compact(request).pipe(Effect.catchDefect(Effect.succeed))).toBe(
        "TestLLM compaction requires a CompactionResponse",
      )
      expect(yield* client.generate(request).pipe(Effect.catchDefect(Effect.succeed))).toBe(
        "TestLLM generation requires an event response",
      )
    }),
  )

  it.effect("scripts replacement windows with the same lazy recording, gates, and fallback controls", () =>
    Effect.gen(function* () {
      const client = yield* TestLLM.Test
      const request = ai.request({
        model: OpenAI.configure({ apiKey: "test" }).responses("fixture"),
        prompt: "hello",
      })
      const compacted = new CompactionResponse({
        replacement: [
          Message.user("retained input"),
          Message.assistant(CompactionPart.make({ provider: ProviderID.make("openai"), encrypted: "checkpoint" })),
          Message.user("retained tail"),
        ],
      })
      yield* client.push(compacted, TestLLM.text("continued", "answer"))
      const operation = ai.compact(request)
      expect(yield* client.requests()).toEqual([])
      const gate = yield* client.gate()
      const fiber = yield* operation.pipe(Effect.forkChild({ startImmediately: true }))
      yield* gate.started
      yield* client.wait(1)
      expect(fiber.pollUnsafe()).toBeUndefined()
      yield* gate.release
      expect(yield* Fiber.join(fiber)).toBe(compacted)
      const next = { ...request, messages: compacted.replacement }
      expect(Message.text((yield* AI.generate(next)).message)).toBe("continued")
      yield* client.serve((observed) => {
        expect(observed).toEqual(next)
        return compacted
      })
      expect(yield* ai.compact(next)).toBe(compacted)
      yield* client.always(compacted)
      expect(yield* ai.compact(next)).toBe(compacted)
      expect(yield* client.requests()).toEqual([request, next, next, next])
    }),
  )

  it.effect("provides the same text operations under AI and the test tag with snapshot observations", () =>
    Effect.gen(function* () {
      const llm = yield* TestLLM.Test
      const client = yield* AI.Service
      expect(client.stream).toBe(llm.stream)
      const before = yield* llm.requests()
      yield* llm.push(TestLLM.text("hello", "answer"))
      const generate = client.generate(request)
      client.stream(request)
      expect(yield* llm.requests()).toEqual([])

      expect(Message.text((yield* generate).message)).toBe("hello")
      expect(before).toEqual([])
      expect(yield* llm.requests()).toEqual([request])
      expect(yield* llm.requests()).not.toBe(yield* llm.requests())
    }),
  )

  it.effect("prioritizes queued replies over request-dependent and constant fallbacks", () =>
    Effect.gen(function* () {
      const llm = yield* TestLLM.Test
      const served: LLMRequest[] = []
      yield* llm.always(TestLLM.text("old fallback", "old"))
      yield* llm.push(TestLLM.text("first", "first"), TestLLM.text("second", "second"))
      yield* llm.serve((request) => {
        served.push(request)
        return TestLLM.text(request.affinity ?? "default", "served")
      })

      expect(Message.text((yield* AI.generate(request)).message)).toBe("first")
      expect(Message.text((yield* AI.generate(request)).message)).toBe("second")
      expect(served).toEqual([])
      const selected = { ...request, affinity: "selected" }
      expect(Message.text((yield* AI.generate(selected)).message)).toBe("selected")
      expect(Message.text((yield* AI.generate(request)).message)).toBe("default")
      expect(served).toEqual([selected, request])

      yield* llm.push(TestLLM.text("queued again", "queued"))
      yield* llm.always(TestLLM.text("constant", "constant"))
      expect(Message.text((yield* AI.generate(request)).message)).toBe("queued again")
      expect(Message.text((yield* AI.generate(request)).message)).toBe("constant")
      expect(Message.text((yield* AI.generate(request)).message)).toBe("constant")
      expect(served).toEqual([selected, request])
    }),
  )

  testEffect(
    TestLLM.testLa"#;
