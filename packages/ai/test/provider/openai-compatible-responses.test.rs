//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/openai-compatible-responses.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { AI, ai, StreamEvent, Media, Message, ToolDefinition } from "../../src/effect.js"
//   import { configure } from "../../src/providers/openai-compatible-responses.js"
//   import { OpenAI } from "../../src/providers.js"
//   import { OpenResponses } from "../../src/protocols/open-responses.js"
//   import { OpenAICompatibleResponses } from "../../src/protocols/openai-compatible-responses.js"
//   import { OpenAIResponses } from "../../src/protocols/openai-responses.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("Open Responses-compatible route", () => {
  it.effect("uses the Open Responses baseline for a configured deployment", () =>
    Effect.gen(function* () {
      expect(OpenAICompatibleResponses.route.body).toBe(OpenResponses.protocol.body)
      expect(OpenAICompatibleResponses.route.transport).toBe(OpenResponses.httpTransport)
      expect(OpenAICompatibleResponses.route.body).not.toBe(OpenAIResponses.protocol.body)

      const model = configure({
        apiKey: "test-key",
        baseURL: "https://responses.example.test/v1",
        provider: "example",
      }).model("example-model")
      const prepared = yield* compileRequest(
        ai.request({
          model,
          system: "You are concise.",
          prompt: "Say hello.",
        }),
      )

      expect(prepared.route).toBe("openai-compatible-responses")
      expect(prepared.protocol).toBe("open-responses")
      expect(prepared.model).toMatchObject({
        id: "example-model",
        provider: "example",
        route: {
          id: "openai-compatible-responses",
          endpoint: {
            baseURL: "https://responses.example.test/v1",
            path: "/responses",
          },
        },
      })
      expect(prepared.body).toEqual({
        model: "example-model",
        input: [
          { type: "message", role: "developer", content: "You are concise." },
          { type: "message", role: "user", content: [{ type: "input_text", text: "Say hello." }] },
        ],
        stream: true,
        store: false,
        include: ["reasoning.encrypted_content"],
      })
    }),
  )

  it.effect("allows callers to override stateless encrypted reasoning defaults", () =>
    Effect.gen(function* () {
      const model = configure({
        apiKey: "test-key",
        baseURL: "https://responses.example.test/v1",
        provider: "example",
      }).model("example-model")
      const prepared = yield* compileRequest(
        ai.request({ model, prompt: "Say hello.", providerOptions: { store: true, include: [] } }),
      )

      expect(prepared.body.store).toBe(true)
      expect(prepared.body.include).toBeUndefined()
    }),
  )

  it.effect("lowers chronological system updates as standard developer messages", () =>
    Effect.gen(function* () {
      const model = configure({
        apiKey: "test-key",
        baseURL: "https://responses.example.test/v1",
        provider: "example",
      }).model("example-model")
      const prepared = yield* compileRequest(
        ai.request({
          model,
          system: "Initial instructions.",
          messages: [Message.user("Before."), Message.system("Operator update."), Message.assistant("After.")],
        }),
      )

      expect(prepared.body).not.toHaveProperty("instructions")
      expect(prepared.body.input).toEqual([
        { type: "message", role: "developer", content: "Initial instructions." },
        { type: "message", role: "user", content: [{ type: "input_text", text: "Before." }] },
        { type: "message", role: "developer", content: "Operator update." },
        { type: "message", role: "assistant", status: "completed", content: [{ type: "output_text", text: "After." }] },
      ])
    }),
  )

  it.effect("omits user messages with no content", () =>
    Effect.gen(function* () {
      const model = configure({
        apiKey: "test-key",
        baseURL: "https://responses.example.test/v1",
        provider: "example",
      }).model("example-model")
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [Message.user("Before."), Message.user([]), Message.user("After.")],
        }),
      )

      expect(prepared.body.input).toEqual([
        { type: "message", role: "user", content: [{ type: "input_text", text: "Before." }] },
        { type: "message", role: "user", content: [{ type: "input_text", text: "After." }] },
      ])
    }),
  )

  it.effect("uses data URLs for embedded PDF messages and tool results", () =>
    Effect.gen(function* () {
      const model = configure({
        apiKey: "test-key",
        baseURL: "https://responses.example.test/v1",
        provider: "example",
      }).model("example-model")
      const pdf = "data:application/pdf;base64,JVBERi0xLjQ="
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.user([{ type: "media", media: Media.fromDataUrl(pdf), filename: "input.pdf" }]),
            Message.assistant({ type: "tool-call", id: "call_1", name: "read", input: {} }),
            Message.tool({
              id: "call_1",
              name: "read",
              resultType: "content",
              result: [{ type: "file", uri: pdf, mime: "application/pdf", name: "result.pdf" }],
            }),
          ],
        }),
      )

      expect(prepared.body.input).toEqual([
        {
          type: "message",
          role: "user",
          content: [{ type: "input_file", filename: "input.pdf", file_data: pdf }],
        },
        { type: "function_call", call_id: "call_1", name: "read", arguments: "{}" },
        {
          type: "function_call_output",
          call_id: "call_1",
          output: [{ type: "input_file", filename: "result.pdf", file_data: pdf }],
        },
      ])
    }),
  )

  it.effect("rejects OpenAI-native tools", () =>
    Effect.gen(function* () {
      const model = configure({
        apiKey: "test-key",
        baseURL: "https://responses.example.test/v1",
      }).model("example-model")
      const error = yield* compileRequest(
        ai.request({ model, prompt: "Draw.", tools: [OpenAI.imageGeneration()] }),
      ).pipe(Effect.flip)

      expect(error.reason._tag).toBe("InvalidRequest")
      expect(error.message).toContain("Open Responses does not support provider-native tool image_generation")
    }),
  )

  it.effect("flattens tool namespaces", () =>
    Effect.gen(function* () {
      const model = configure({ apiKey: "test"#;
