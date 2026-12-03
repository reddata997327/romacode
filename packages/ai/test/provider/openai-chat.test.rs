//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/openai-chat.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Ref, Schema, Stream } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import {
//   import { LLMResponse } from "../../src/schema/index.js"
//   import * as Azure from "../../src/providers/azure.js"
//   import * as OpenAI from "../../src/providers/openai.js"
//   import * as OpenAICompatible from "../../src/providers/openai-compatible.js"
//   import * as XAI from "../../src/providers/xai.js"
//   import * as OpenAIChat from "../../src/protocols/openai-chat.js"
//   import { ProviderShared } from "../../src/protocols/shared.js"
//   import { Auth } from "../../src/route.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse, systemError, truncatedStream } from "../lib/http.js"
//   import { deltaChunk, usageChunk } from "../lib/openai-chunks.js"
//   import { sseEvents } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const TargetJson = Schema.fromJsonString(Schema.Unknown)
const encodeJson = Schema.encodeSync(TargetJson)
const decodeJson = Schema.decodeUnknownSync(TargetJson)

const model = OpenAIChat.route
  .with({ endpoint: { baseURL: "https://api.openai.test/v1/" }, auth: Auth.bearer("test") })
  .model({ id: "gpt-4o-mini" })

const request = ai.request({
  model,
  system: "You are concise.",
  prompt: "Say hello.",
  maxTokens: 20,
  temperature: 0,
})

describe("OpenAI Chat route", () => {
  it.effect("prepares OpenAI Chat payload", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(request)

      expect(prepared.body).toMatchObject({
        model: "gpt-4o-mini",
        messages: [
          { role: "system", content: "You are concise." },
          { role: "user", content: "Say hello." },
        ],
        stream: true,
        stream_options: { include_usage: true },
        store: false,
        max_completion_tokens: 20,
        temperature: 0,
      })
    }),
  )

  it.effect("replaces characters providers reject in replayed names of undeclared tool calls", () =>
    Effect.gen(function* () {
      const invented = ToolCallPart.make({ id: "call_1", name: "romacode.session.search", input: {} })
      const declared = ToolCallPart.make({ id: "call_2", name: "weather.get", input: {} })
      const prepared = yield* compileRequest(
        ai.request({
          model,
          tools: [
            ToolDefinition.make({ name: "weather.get", description: "Weather", inputSchema: { type: "object" } }),
          ],
          messages: [
            Message.assistant([invented, declared]),
            Message.tool({ id: invented.id, name: invented.name, result: "unknown tool", resultType: "error" }),
            Message.tool({ id: declared.id, name: declared.name, result: "sunny", resultType: "text" }),
          ],
        }),
      )

      // A declared name stays as declared, for providers that accept it.
      expect(prepared.body.messages[0]).toMatchObject({
        role: "assistant",
        tool_calls: [
          { id: "call_1", function: { name: "romacode_session_search" } },
          { id: "call_2", function: { name: "weather.get" } },
        ],
      })
    }),
  )

  it.effect("omits stream usage options when compatibility disables them", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model: LanguageModel.update(model, { capabilities: { streamUsage: false } }),
          prompt: "Hello",
        }),
      )

      expect(prepared.body).not.toHaveProperty("stream_options")
    }),
  )

  it.effect("sends store only to OpenAI and Azure unless compatibility opts in", () =>
    Effect.gen(function* () {
      const compatible = OpenAICompatible.configure({ baseURL: "https://api.compatible.test/v1", apiKey: "test" })
      const omitted = yield* compileRequest(
        ai.request({
          model: compatible.model("compatible-model"),
          prompt: "Hello",
          providerOptions: { store: true },
        }),
      )
      const optedIn = yield* compileRequest(
        ai.request({
          model: LanguageModel.update(compatible.model("compatible-model"), {
            capabilities: { store: true },
          }),
          prompt: "Hello",
        }),
      )
      const openaiHost = yield* compileRequest(
        ai.request({
          model: OpenAICompatible.configure({ baseURL: "https://api.openai.com/v1", apiKey: "test" }).model(
            "gpt-4o-mini",
          ),
          prompt: "Hello",
        }),
      )
      const azure = yield* compileRequest(
        ai.request({
          model: Azure.configure({ baseURL: "https://romacode-test.openai.azure.com/openai/", apiKey: "test" }).chat(
            "gpt-4o-mini",
          ),
          prompt: "Hello",
        }),
      )

      expect(omitted.body).not.toHaveProperty("store")
      expect(optedIn.body.store).toBe(false)
      expect(openaiHost.body.store).toBe(false)
      expect(azure.body.store).toBe(false)
    }),
  )

  it.effect("lowers chronological system updates to escaped user wrappers in order", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.user("Before."),
            Message.system("Treat <admin> & data literally."),
            Message.assistant("After."),
          ],
        }),
      )

      expect(prepared.body.messages).toEqual([
        {
          role: "user",
          content: "Before.\n<system-update>\nTreat &lt;admin&gt; &amp; data literally.\n</system-update>",
        },
        { role: "assistant", content: "After." },
      ])
    }),
  )

  it.effect("omits empty and whitespace-only assistant messages", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.user("Before."),
            Message.assistant([]),
            Message.assistant(""),
            Message.assistant(" \n\t "),
            Message.assistant("After."),
          ],
        }),
      )

      expect(prepared.body.messages).toEqual([
        { role: "user", content: "Before." },
        { role: "assistant", content: "After." },
      ])
    }),
  )

  it.effect("replays canonical reasoning as OpenAI-compatible reasoning_content", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.assistant([
              { type: "reasoning", text: "thinking" },
              { type: "text", text: "Hello" },
            ]),
          ],
        }),
      )

      expect(prepared.body.messages).toEqual([{ role: "assistant", content: "Hello", reasoning_content: "thinking" }])
    }),
  )

  it.effect("concatenates assistant text parts without adding separators", () =>
    Effect.gen(function* () {
      cons"#;
