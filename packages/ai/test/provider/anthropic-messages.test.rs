//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/anthropic-messages.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import {
//   import { Auth, Endpoint, Route } from "../../src/route.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { AnthropicMessages } from "../../src/protocols/anthropic-messages.js"
//   import { GoogleVertexMessages, Meta } from "../../src/providers.js"
//   import { continuationRequest, nativeAnthropicMessagesContinuation } from "../continuation-scenarios.js"
//   import { it } from "../lib/effect.js"
//   import { dynamicResponse, fixedResponse } from "../lib/http.js"
//   import { sseEvents, sseNamedEvent, sseRaw } from "../lib/sse.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = AnthropicMessages.route
  .with({ endpoint: { baseURL: "https://api.anthropic.test/v1/" }, auth: Auth.header("x-api-key", "test") })
  .model({ id: "claude-sonnet-4-5" })

const opus48 = AnthropicMessages.route
  .with({ endpoint: { baseURL: "https://api.anthropic.test/v1/" }, auth: Auth.header("x-api-key", "test") })
  .model({ id: "claude-opus-4-8" })

const compileUnsignedReasoning = (model: LLMRequest["model"]) =>
  compileRequest(
    ai.request({
      model,
      messages: [Message.assistant([{ type: "reasoning", text: "unsigned reasoning" }])],
      cache: "none",
    }),
  )

const vertexOpus48 = GoogleVertexMessages.configure({
  accessToken: "test",
  location: "global",
  project: "test",
}).model("claude-opus-4-8")

const request = ai.request({
  model,
  system: { type: "text", text: "You are concise.", cache: new CacheHint({ type: "ephemeral" }) },
  prompt: "Say hello.",
  // This fixture predates the `cache: "auto"` default; pin the policy off so
  // existing wire-shape assertions only see the manual hint on the system part.
  cache: "none",
  maxTokens: 20,
  temperature: 0,
})

type AnthropicToolResult = Extract<
  AnthropicMessages.AnthropicMessagesBody["messages"][number]["content"][number],
  { readonly type: "tool_result" }
>

const expectToolResult = (body: AnthropicMessages.AnthropicMessagesBody): AnthropicToolResult => {
  const result = body.messages
    .flatMap((message) => (message.role === "user" ? message.content : []))
    .find((block): block is AnthropicToolResult => block.type === "tool_result")
  expect(result).toBeDefined()
  return result!
}

describe("Anthropic Messages route", () => {
  it.effect("prepares Anthropic Messages target", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(request)

      expect(prepared.body).toEqual({
        model: "claude-sonnet-4-5",
        system: [{ type: "text", text: "You are concise.", cache_control: { type: "ephemeral" } }],
        messages: [{ role: "user", content: [{ type: "text", text: "Say hello." }] }],
        stream: true,
        max_tokens: 20,
        temperature: 0,
      })
    }),
  )

  it.effect("omits empty system text while preserving whitespace", () =>
    Effect.gen(function* () {
      const empty = yield* compileRequest({ ...request, system: [{ type: "text", text: "" }] })
      const whitespace = yield* compileRequest({ ...request, system: [{ type: "text", text: " " }] })

      expect(empty.body.system).toBeUndefined()
      expect(whitespace.body.system).toEqual([{ type: "text", text: " " }])
    }),
  )

  it.effect("filters whitespace-only text and removes empty messages", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [
            Message.user(" \n\t"),
            Message.user([]),
            Message.user([
              { type: "text", text: "" },
              { type: "text", text: "  Keep this spacing.  " },
              { type: "text", text: " \n\t" },
            ]),
            Message.assistant(" \n\t"),
            Message.assistant([]),
            Message.assistant([{ type: "reasoning", text: "" }]),
            Message.assistant([
              { type: "text", text: "" },
              { type: "reasoning", text: "", providerMetadata: { anthropic: { signature: "sig_1" } } },
            ]),
          ],
          cache: "none",
        }),
      )

      expect(prepared.body.messages).toEqual([
        { role: "user", content: [{ type: "text", text: "  Keep this spacing.  " }] },
        { role: "assistant", content: [{ type: "thinking", thinking: "", signature: "sig_1" }] },
      ])
    }),
  )

  it.effect("lowers adaptive thinking settings with effort", () =>
    Effect.gen(function* () {
      const prepared = yield* compileRequest({
        ...request,
        providerOptions: {
          thinking: { type: "adaptive", display: "summarized" },
          effort: "low",
        },
      })

      expect(prepared.body).toMatchObject({
        thinking: { type: "adaptive", display: "summarized" },
        output_config: { effort: "low" },
      })
    }),
  )

  it.effect("normalizes enabled and disabled thinking settings", () =>
    Effect.gen(function* () {
      const enabled = yield* compileRequest({
        ...request,
        maxTokens: 4_096,
        providerOptions: { thinking: { type: "enabled", budgetTokens: 1_024 } },
      })
      const legacy = yield* compileRequest({
        ...request,
        maxTokens: 4_096,
        providerOptions: { thinking: { type: "enabled", budget_tokens: 2_048 } },
      })
      const disabled = yield* compileRequest({ ...request, providerOptions: { thinking: { type: "disabled" } } })

      expect(enabled.body.thinking).toEqual({ type: "enabled", budget_tokens: 1_024 })
      expect(legacy.body.thinking).toEqual({ type: "enabled", budget_tokens: 2_048 })
      expect(disabled.body.thinking).toEqual({ type: "disabled" })
    }),
  )

  it.effect("fits the thinking budget to half the output limit", () =>
    Effect.gen(function* () {
      const thinking = (maxTokens: number) =>
        compileRequest({
          ...request,
          maxTokens,
          providerOptions: { thinking: { type: "enabled", budgetTokens: 31_999 } },
        }).pipe(Effect.map((prepared) => prepared.body.thinking))

      expect(yield* thinking(64_000)).toEqual({ type: "enabled", budget_tokens: 31_999 })
      expect(yield* thinking(20_000)).toEqual({ type: "enabled", budget_tokens: 10_000 })
      expect(yield* thinking(1_500)).toEqual({ type: "enabled", budget_tokens: 1_024 })
    }),
  )

  it.effect("rejects enabled thinking without a budget", () =>
    Effect.gen(function* () {
      const error = yield* compileRequest({ ...request, providerOptions: { thinking: { type: "enabled" } } }).pipe(
        Effect.flip,
      )

      expect(error.reason._tag).toBe("InvalidRequest")
      expect(error.message)."#;
