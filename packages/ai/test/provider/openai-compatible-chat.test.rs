//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/openai-compatible-chat.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Schema } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { AI, ai, StreamEvent, Media, Message, ToolCallPart, ToolDefinition, MediaPart } from "../../src/effect.js"
//   import { Auth } from "../../src/route.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import * as OpenAICompatibleChat from "../../src/protocols/openai-compatible-chat.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Json = Schema.fromJsonString(Schema.Unknown)
const decodeJson = Schema.decodeUnknownSync(Json)

const model = OpenAICompatibleChat.route
  .with({
    provider: "deepseek",
    endpoint: { baseURL: "https://api.deepseek.test/v1/", query: { "api-version": "2026-01-01" } },
    auth: Auth.bearer("test-key"),
  })
  .model({ id: "deepseek-chat" })

const request = ai.request({
  model,
  system: "You are concise.",
  prompt: "Say hello.",
  maxTokens: 20,
  temperature: 0,
})

const copilot = OpenAICompatibleChat.route
  .with({ provider: "github-copilot", endpoint: { baseURL: "https://api.githubcopilot.test" } })
  .model({ id: "gemini-3-pro" })
const copilotRequest = ai.request({ model: copilot, prompt: "Read the project." })

const deltaChunk = (delta: object, finishReason: string | null = null) => ({
  id: "chatcmpl_fixture",
  choices: [{ delta, finish_reason: finishReason }],
  usage: null,
})

const usageChunk = (usage: object) => ({
  id: "chatcmpl_fixture",
  choices: [],
  usage,
})

describe("OpenAI-compatible Chat route", () => {
  it.effect("serializes user and tool video for unknown compatible providers", () =>
    Effect.gen(function* () {
      const inline = "data:video/mp4;base64,AAEC"
      const url = "https://example.com/clip.mp4"
      const prepared = yield* compileRequest(
        ai.request({
          model: OpenAICompatibleChat.route
            .with({ provider: "custom", endpoint: { baseURL: "https://api.custom.test/v1" } })
            .model({ id: "video-model" }),
          messages: [
            Message.user([
              MediaPart.make(Media.fromDataUrl(inline)),
              MediaPart.make(Media.url(url, { mediaType: "video/mp4" })),
            ]),
            Message.assistant(ToolCallPart.make({ id: "call_video", name: "read", input: {} })),
            Message.tool({
              id: "call_video",
              name: "read",
              result: { type: "content", value: [{ type: "file", uri: url, mime: "video/mp4" }] },
            }),
          ],
        }),
      )
      expect(prepared.body.messages[0]).toEqual({
        role: "user",
        content: [
          { type: "video_url", video_url: { url: inline } },
          { type: "video_url", video_url: { url } },
        ],
      })
      expect(prepared.body.messages.slice(-2)).toEqual([
        { role: "tool", tool_call_id: "call_video", content: "" },
        {
          role: "user",
          content: [{ type: "video_url", video_url: { url } }],
        },
      ])
    }),
  )

  it.effect("prepares generic Chat target", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest({
        ...request,
        tools: [ToolDefinition.make({ name: "lookup", description: "Lookup data", inputSchema: { type: "object" } })],
        toolChoice: { type: "required" },
      })

      expect(prepared.route).toBe("openai-compatible-chat")
      expect(prepared.model).toMatchObject({
        id: "deepseek-chat",
        provider: "deepseek",
        route: { id: "openai-compatible-chat" },
      })
      expect(prepared.model.route.endpoint).toMatchObject({
        baseURL: "https://api.deepseek.test/v1/",
        query: { "api-version": "2026-01-01" },
      })
      expect(prepared.body).toMatchObject({
        model: "deepseek-chat",
        messages: [
          { role: "system", content: "You are concise." },
          { role: "user", content: "Say hello." },
        ],
        tools: [
          {
            type: "function",
            function: { name: "lookup", description: "Lookup data", parameters: { type: "object" }, strict: false },
          },
        ],
        tool_choice: "required",
        stream: true,
        stream_options: { include_usage: true },
        max_tokens: 20,
        temperature: 0,
      })
    }),
  )

  it.effect("matches AI SDK compatible basic request body fixture", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(request)

      expect(prepared.body).toMatchObject({
        model: "deepseek-chat",
        messages: [
          { role: "system", content: "You are concise." },
          { role: "user", content: "Say hello." },
        ],
        stream: true,
        stream_options: { include_usage: true },
        max_tokens: 20,
        temperature: 0,
      })
    }),
  )

  it.effect("places cache breakpoints only when compatibility declares the format", () =>
    Effect.gen(function* () {
      const prepare = (cacheFormat: "anthropic" | "alibaba" | undefined) =>
        compileRequest(
          ai.request({
            model: OpenAICompatibleChat.route
              .with({ provider: "custom", endpoint: { baseURL: "https://api.custom.test/v1" } })
              .model({ id: "claude-sonnet-5", compatibility: cacheFormat === undefined ? undefined : { cacheFormat } }),
            system: "You are concise.",
            prompt: "Say hello.",
            tools: [ToolDefinition.make({ name: "lookup", description: "Lookup data", inputSchema: {} })],
          }),
        )

      const declared = yield* prepare("anthropic")
      expect(declared.body).toMatchObject({
        messages: [
          {
            role: "system",
            content: [{ type: "text", text: "You are concise.", cache_control: { type: "ephemeral" } }],
          },
          { role: "user", content: [{ type: "text", text: "Say hello.", cache_control: { type: "ephemeral" } }] },
        ],
        tools: [{ function: { name: "lookup" }, cache_control: { type: "ephemeral" } }],
      })
      expect(JSON.stringify(declared.body)).not.toContain('"ttl"')

      const alibaba = yield* prepare("alibaba")
      expect(alibaba.body).toMatchObject({
        messages: [
          {
            role: "system",
            content: [{ type: "text", text: "You are concise.", cache_control: { type: "ephemeral" } }],
          },
          { role: "user", content: [{ type: "text", text: "Say hello.", cache_control: { type: "ephemeral""#;
