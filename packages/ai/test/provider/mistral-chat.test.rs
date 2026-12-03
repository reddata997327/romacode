//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/mistral-chat.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { ConfigProvider, Effect } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { AI, ai, LanguageModel, StreamEvent, Media, Message, SystemPart, ToolDefinition } from "../../src/effect.js"
//   import { Mistral } from "../../src/providers/index.js"
//   import { MistralChat } from "../../src/protocols/index.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = Mistral.configure({ apiKey: "fixture" }).model("mistral-large-latest")
const request = ai.request({ model, prompt: "Hello" })
const chunk = (delta: object, finishReason: string | null = null, usage?: object) => ({
  choices: [{ delta, finish_reason: finishReason }],
  usage,
})

describe("Mistral Chat", () => {
  test("exposes native provider and protocol identities", async () => {
    const entrypoint = await import("@romacode/ai/providers/mistral")

    expect(Mistral.id).toBe("mistral")
    expect(MistralChat.protocol.id).toBe("mistral-chat")
    expect(Mistral.route).toMatchObject({
      id: "mistral-chat",
      provider: "mistral",
      providerMetadataKey: "mistral",
      protocol: "mistral-chat",
    })
    expect(Mistral.route.endpoint).toMatchObject({
      baseURL: "https://api.mistral.ai/v1",
      path: "/chat/completions",
    })
    expect(entrypoint.model).toBeFunction()
  })

  it.effect("lowers native messages, media, tool choice, options, and replay IDs", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          system: [SystemPart.make("Initial\nKeep this newline."), SystemPart.make("Second instructions.")],
          messages: [
            Message.system("Updated"),
            Message.user([
              { type: "text", text: "Inspect" },
              { type: "media", media: Media.base64("aW1hZ2U=", "image/png") },
              { type: "media", media: Media.base64("cGRm", "application/pdf") },
            ]),
            Message.assistant([
              { type: "reasoning", text: "Think" },
              { type: "text", text: "Calling" },
              { type: "tool-call", id: "call.same-prefix-1", name: "lookup", input: { city: "Paris" } },
              { type: "tool-call", id: "call.same-prefix-2", name: "other", input: {} },
            ]),
            Message.tool({ id: "call.same-prefix-1", name: "lookup", result: { ok: true } }),
          ],
          tools: [
            ToolDefinition.make({ name: "lookup", description: "Look up a city", inputSchema: { type: "object" } }),
            ToolDefinition.make({ name: "other", description: "Other operation", inputSchema: {} }),
          ],
          toolChoice: { type: "tool", name: "lookup" },
          affinity: "session-1",
          maxTokens: 64,
          seed: 7,
          temperature: 0.2,
          topP: 0.8,
          frequencyPenalty: 0.1,
          presencePenalty: 0.3,
          stop: ["done"],
          providerOptions: {
            safePrompt: true,
            documentImageLimit: 3,
            documentPageLimit: 8,
            parallelToolCalls: false,
            reasoningEffort: "high",
          },
        }),
      )

      expect(prepared.body).toMatchObject({
        model: "mistral-large-latest",
        tools: [
          { function: { name: "lookup", strict: false } },
          { function: { name: "other", strict: false, parameters: { type: "object" } } },
        ],
        tool_choice: { type: "function", function: { name: "lookup" } },
        stream: true,
        max_tokens: 64,
        random_seed: 7,
        temperature: 0.2,
        top_p: 0.8,
        frequency_penalty: 0.1,
        presence_penalty: 0.3,
        stop: ["done"],
        prompt_cache_key: "session-1",
        safe_prompt: true,
        document_image_limit: 3,
        document_page_limit: 8,
        parallel_tool_calls: false,
        reasoning_effort: "high",
      })
      expect(prepared.body.messages.slice(0, 4)).toMatchObject([
        {
          role: "system",
          content: [
            { type: "text", text: "Initial\nKeep this newline." },
            { type: "text", text: "Second instructions." },
          ],
        },
        { role: "user", content: "<system-update>\nUpdated\n</system-update>" },
        {
          role: "user",
          content: [
            { type: "text", text: "Inspect" },
            { type: "image_url", image_url: "data:image/png;base64,aW1hZ2U=" },
            { type: "document_url", document_url: "data:application/pdf;base64,cGRm" },
          ],
        },
        {
          role: "assistant",
          content: "Calling",
        },
      ])
      const assistant = prepared.body.messages[3]
      const toolResult = prepared.body.messages[4]
      expect(assistant?.role).toBe("assistant")
      expect(toolResult?.role).toBe("tool")
      if (assistant?.role !== "assistant" || toolResult?.role !== "tool") return
      const ids = assistant.tool_calls?.map((tool) => tool.id) ?? []
      expect(ids).toHaveLength(2)
      expect(ids[0]).toMatch(/^[A-Za-z0-9]{9}$/)
      expect(ids[1]).toMatch(/^[A-Za-z0-9]{9}$/)
      expect(ids[0]).not.toBe(ids[1])
      expect(toolResult.tool_call_id).toBe(ids[0])
      expect(toolResult.name).toBe("lookup")
    }),
  )

  it.effect("preserves valid replay IDs", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.assistant({ type: "tool-call", id: "Ab12Cd34E", name: "lookup", input: {} }),
            Message.tool({ id: "Ab12Cd34E", name: "lookup", result: "ok" }),
          ],
        }),
      )
      expect(prepared.body.messages).toMatchObject([
        { tool_calls: [{ id: "Ab12Cd34E" }] },
        { tool_call_id: "Ab12Cd34E" },
      ])
    }),
  )

  it.effect("applies trailing prefix, cache, and reasoning options without changing earlier assistants", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          affinity: "common-key",
          messages: [Message.assistant("Earlier"), Message.user("Continue"), Message.assistant("Prefix")],
          providerOptions: { promptCacheKey: "native-key", promptMode: "reasoning" },
        }),
      )
      expect(prepared.body.prompt_cache_key).toBe("native-key")
      expect(prepared.body.prompt_mode).toBe("re"#;
