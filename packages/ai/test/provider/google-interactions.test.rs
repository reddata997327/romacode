//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/google-interactions.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Deferred, Effect, Fiber, Stream } from "effect"
//   import { AI, ai, isRetryable, Media, Message, MediaPart } from "../../src/effect.js"
//   import { Google } from "../../src/providers.js"
//   import { compileRequest } from "../../src/testing.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = Google.configure({ apiKey: "test", baseURL: "https://generativelanguage.test/v1beta" }).interactions(
  "gemini-3.8-flash",
)

const generate = (...events: ReadonlyArray<unknown>) =>
  AI.generate(ai.request({ model, prompt: "Hi" })).pipe(Effect.provide(fixedResponse(sseEvents(...events))))

describe("Google Interactions", () => {
  it.effect("sends Gemini safety settings in the Interactions request", () =>
    Effect.gen(function* () {
      const bodies: unknown[] = []
      const layer = dynamicResponse((input) =>
        Effect.sync(() => {
          bodies.push(JSON.parse(input.text))
          return input.respond(
            sseEvents({ event_type: "interaction.completed", interaction: { status: "completed" } }),
            {
              headers: { "content-type": "text/event-stream" },
            },
          )
        }),
      )
      const configured = Google.configure({
        apiKey: "test",
        baseURL: "https://generativelanguage.test/v1beta",
        providerOptions: {
          safetySettings: [
            { category: "HARM_CATEGORY_HARASSMENT", threshold: "BLOCK_LOW_AND_ABOVE" },
            { category: "HARM_CATEGORY_HATE_SPEECH", threshold: "BLOCK_ONLY_HIGH" },
          ],
        },
      }).interactions("gemini-3.8-flash")
      yield* AI.generate(ai.request({ model: configured, prompt: "Hi" })).pipe(Effect.provide(layer))

      expect(bodies).toHaveLength(1)
      expect(bodies[0]).toHaveProperty("safety_settings", [
        { type: "harassment", threshold: "block_low_and_above" },
        { type: "hate_speech", threshold: "block_only_high" },
      ])
      expect(bodies[0]).not.toHaveProperty("safetySettings")
    }),
  )

  it.effect("lowers DOCX as a document and rejects an undocumented Office MIME type", () =>
    Effect.gen(function* () {
      const docx = "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
      const docm = "application/vnd.ms-word.document.macroenabled.12"
      const request = (mime: string) => ai.request({ model, prompt: MediaPart.make(Media.base64("UEsDBA==", mime)) })

      const compiled = yield* compileRequest(request(docx))
      expect(compiled.body.input).toEqual([
        { type: "user_input", content: [{ type: "document", mime_type: docx, data: "UEsDBA==" }] },
      ])

      const error = yield* compileRequest(request(docm)).pipe(Effect.flip)
      expect(error.reason).toMatchObject({
        _tag: "InvalidRequest",
        message: `Google Interactions does not support ${docm} document input`,
      })
    }),
  )

  it.effect("classifies premature EOF before interaction.completed as an incomplete stream", () =>
    Effect.gen(function* () {
      const error = yield* generate(
        { event_type: "interaction.created", interaction: { id: "int_1" } },
        { event_type: "step.start", index: 0, step: { type: "model_output", content: [] } },
        { event_type: "step.delta", index: 0, delta: { type: "text", text: "Partial" } },
      ).pipe(Effect.flip)

      expect(error.reason).toMatchObject({
        _tag: "InvalidProviderOutput",
        route: "google/google-interactions",
        message: "The provider response ended unexpectedly.",
        classification: "incomplete-stream",
      })
      expect(error.partial && Message.text(error.partial.message)).toBe("Partial")
      expect(isRetryable(error)).toBe(true)
    }),
  )

  it.effect("normalizes completed interactions that emitted function_call steps to tool-calls", () =>
    Effect.gen(function* () {
      const withToolCall = yield* generate(
        {
          event_type: "step.start",
          index: 0,
          step: { type: "function_call", id: "call_1", name: "lookup", arguments: { query: "weather" } },
        },
        { event_type: "step.stop", index: 0 },
        { event_type: "interaction.completed", interaction: { id: "int_1", status: "completed" } },
      )
      const textOnly = yield* generate(
        { event_type: "step.start", index: 0, step: { type: "model_output", content: [] } },
        { event_type: "step.delta", index: 0, delta: { type: "text", text: "Done." } },
        { event_type: "step.stop", index: 0 },
        { event_type: "interaction.completed", interaction: { id: "int_2", status: "completed" } },
      )

      expect(Message.toolCalls(withToolCall.message)).toMatchObject([
        { id: "call_1", name: "lookup", input: { query: "weather" } },
      ])
      expect(withToolCall.finish).toEqual({ reason: "tool-calls", raw: "completed" })
      expect(textOnly.finish).toEqual({ reason: "stop", raw: "completed" })
    }),
  )

  it.effect("marks malformed and unexpected tool-call failures as retryable incomplete streams", () =>
    Effect.gen(function* () {
      const codes = ["malformed_function_call", "malformed_tool_call", "unexpected_tool_call", "malformed_response"]
      for (const code of codes) {
        const completedEvent = {
          event_type: "interaction.completed",
          interaction: { status: "failed", errors: [{ code, message: `Stopped: ${code}` }] },
        }
        const fromCompleted = yield* generate(
          { event_type: "step.start", index: 0, step: { type: "thought", signature: "sig_1" } },
          {
            event_type: "step.delta",
            index: 0,
            delta: { type: "thought_summary", content: { type: "text", text: "Planning tool call" } },
          },
          { event_type: "step.stop", index: 0 },
          completedEvent,
        ).pipe(Effect.flip)

        expect(fromCompleted.reason).toMatchObject({
          _tag: "InvalidProviderOutput",
          route: "google/google-interactions",
          message: `Stopped: ${code}`,
          classification: "incomplete-stream",
          body: JSON.stringify(completedEvent),
        })
        expect(fromCompleted.partial && Message.reasoning(fromCompleted.partial.message)).toBe("Planning tool call")
        expect(isRetryable(fromCompleted)).toBe(true)

        const"#;
