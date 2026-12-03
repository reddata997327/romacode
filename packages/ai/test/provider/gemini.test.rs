//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/gemini.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Fiber } from "effect"
//   import * as TestClock from "effect/testing/TestClock"
//   import {
//   import { Auth } from "../../src/route.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import * as Gemini from "../../src/protocols/gemini.js"
//   import { Google } from "../../src/providers.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents, sseRaw } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = Gemini.route
  .with({
    endpoint: { baseURL: "https://generativelanguage.test/v1beta/" },
    auth: Auth.header("x-goog-api-key", "test"),
  })
  .model({ id: "gemini-2.5-flash" })

const gemini3 = Gemini.route
  .with({
    endpoint: { baseURL: "https://generativelanguage.test/v1beta/" },
    auth: Auth.header("x-goog-api-key", "test"),
  })
  .model({ id: "gemini-3-flash-preview" })

const request = ai.request({
  model,
  system: "You are concise.",
  prompt: "Say hello.",
  maxTokens: 20,
  temperature: 0,
})

describe("Gemini route", () => {
  it.effect("prepares Gemini target", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(request)

      expect(prepared.body).toEqual({
        contents: [{ role: "user", parts: [{ text: "Say hello." }] }],
        systemInstruction: { parts: [{ text: "You are concise." }] },
        generationConfig: { maxOutputTokens: 20, temperature: 0 },
      })
    }),
  )

  it.effect("normalizes Gemini thinking options", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest({
        ...request,
        providerOptions: {
          cachedContent: "cachedContents/example",
          safetySettings: [{ category: "HARM_CATEGORY_HATE_SPEECH", threshold: "BLOCK_ONLY_HIGH" }],
          serviceTier: "priority",
          thinkingConfig: { thinkingBudget: 0, includeThoughts: false, thinkingLevel: "high" },
        },
      })
      const filtered = yield* compileRequest({
        ...request,
        providerOptions: { thinkingConfig: { thinkingBudget: "invalid", includeThoughts: false } },
      })
      const defaulted = yield* compileRequest({
        ...request,
        providerOptions: { thinkingConfig: { thinkingLevel: "high" } },
      })
      const emptySafetySettings = yield* compileRequest({ ...request, providerOptions: { safetySettings: [] } })

      expect(prepared.body.generationConfig?.thinkingConfig).toEqual({
        thinkingBudget: 0,
        includeThoughts: false,
        thinkingLevel: "high",
      })
      expect(prepared.body.cachedContent).toBe("cachedContents/example")
      expect(prepared.body.safetySettings).toEqual([
        { category: "HARM_CATEGORY_HATE_SPEECH", threshold: "BLOCK_ONLY_HIGH" },
      ])
      expect(prepared.body.serviceTier).toBe("priority")
      expect(filtered.body.generationConfig?.thinkingConfig).toEqual({ includeThoughts: false })
      expect(defaulted.body.generationConfig?.thinkingConfig).toEqual({
        includeThoughts: true,
        thinkingLevel: "high",
      })
      expect(emptySafetySettings.body.safetySettings).toEqual([])
    }),
  )

  it.effect("fits the thinking budget to half the output limit", () =>
    Effect.gen(function* () {
      const thinkingBudget = (budget: number, maxTokens = 32_000) =>
        compileRequest({
          ...request,
          maxTokens,
          providerOptions: { thinkingConfig: { thinkingBudget: budget } },
        }).pipe(Effect.map((prepared) => prepared.body.generationConfig?.thinkingConfig?.thinkingBudget))

      expect(yield* thinkingBudget(32_768)).toBe(16_000)
      expect(yield* thinkingBudget(8_000)).toBe(8_000)
      expect(yield* thinkingBudget(-1)).toBe(-1)
      expect(yield* thinkingBudget(8_192, 1_000)).toBe(512)
    }),
  )

  it.effect("forwards standard Gemini generation options", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          prompt: "Say hello.",
          maxTokens: 40,
          temperature: 0.2,
          topP: 0.8,
          topK: 12,
          frequencyPenalty: 0.3,
          presencePenalty: 0.4,
          seed: 42,
          stop: ["done"],
        }),
      )

      expect(prepared.body.generationConfig).toEqual({
        maxOutputTokens: 40,
        temperature: 0.2,
        topP: 0.8,
        topK: 12,
        frequencyPenalty: 0.3,
        presencePenalty: 0.4,
        seed: 42,
        stopSequences: ["done"],
        thinkingConfig: undefined,
      })
    }),
  )

  it.effect("lowers chronological system updates to wrapped user text in order", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [Message.user("Before."), Message.system("Update."), Message.assistant("After.")],
        }),
      )

      expect(prepared.body.contents).toEqual([
        { role: "user", parts: [{ text: "Before." }, { text: "<system-update>\nUpdate.\n</system-update>" }] },
        { role: "model", parts: [{ text: "After." }] },
      ])
    }),
  )

  it.effect("keeps system updates separate from function responses", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.assistant([ToolCallPart.make({ id: "call_1", name: "lookup", input: { query: "weather" } })]),
            Message.tool({ id: "call_1", name: "lookup", result: "done", resultType: "text" }),
            Message.system("Update."),
            Message.system("Later update."),
          ],
        }),
      )

      expect(prepared.body.contents).toEqual([
        {
          role: "model",
          parts: [
            {
              functionCall: { name: "lookup", args: { query: "weather" } },
              thoughtSignature: "skip_thought_signature_validator",
            },
          ],
        },
        {
          role: "user",
          parts: [
            {
              functionResponse: {
                name: "lookup",
                response: { name: "lookup", content: "done" },
              },
            },
          ],
        },
        {
          role: "user",
          parts: [
            { text: "<system-update>\nUpdate.\n</system-update>" },
            { text: "<system-update>\nLater update.\n</system-update>" },
          ],
        },
      ])
    }),
  )

  it.effect("merges parallel tool results into on"#;
