//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/schema.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Schema, Stream } from "effect"
//   import * as OpenAIChat from "../src/protocols/openai-chat.js"
//   import {
//   import { ProviderShared } from "../src/protocols/shared.js"
//   import { Framing } from "../src/route/framing.js"
//   import { it } from "./lib/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = new LanguageModel({
  id: ModelID.make("fake-model"),
  provider: ProviderID.make("fake-provider"),
  route: OpenAIChat.route,
})

const decodeStreamEvent = Schema.decodeUnknownSync(StreamEvent as unknown as Schema.Decoder<StreamEvent>)

describe("llm schema", () => {
  test("rejects invalid event type", () => {
    expect(() => decodeStreamEvent({ type: "bogus" })).toThrow()
  })

  test("finish constructors accept usage input", () => {
    expect(StreamEvent.stepFinish({ index: 0, reason: "stop", usage: { inputTokens: 1 } }).usage).toBeInstanceOf(Usage)
    expect(StreamEvent.finish({ reason: "stop", usage: { outputTokens: 2 } }).usage).toBeInstanceOf(Usage)
  })

  test("content part tagged union exposes guards", () => {
    expect(ContentPart.guards.text({ type: "text", text: "hi" })).toBe(true)
    expect(ContentPart.guards.media({ type: "text", text: "hi" })).toBe(false)
  })

  test("usage make reuses usage instances", () => {
    const usage = Usage.make({ inputTokens: 1 })
    expect(usage).toBeInstanceOf(Usage)
    expect(Usage.make(usage)).toBe(usage)
  })

  test("part makers accept optional fields", () => {
    expect(TextPart.make("hi", { providerMetadata: { openai: { id: "x" } } })).toEqual({
      type: "text",
      text: "hi",
      providerMetadata: { openai: { id: "x" } },
    })
    expect(SystemPart.make("rules", { metadata: { source: "agent" } })).toEqual({
      type: "text",
      text: "rules",
      metadata: { source: "agent" },
    })
    expect(ReasoningPart.make("think", { encrypted: "abc" })).toEqual({
      type: "reasoning",
      text: "think",
      encrypted: "abc",
    })
    expect(EffortPart.make({ effort: "high", previous: "low" })).toEqual({
      type: "effort",
      effort: "high",
      previous: "low",
    })
    expect(EffortPart.make()).toEqual({ type: "effort" })
  })
})

describe("ToolResultValue", () => {
  test("uses the canonical schema guard", () => {
    const cases: ReadonlyArray<{ readonly value: unknown; readonly expected: boolean }> = [
      { value: { type: "json", value: { ok: true } }, expected: true },
      { value: { type: "text", value: "done" }, expected: true },
      { value: { type: "error", value: "failed" }, expected: true },
      { value: { type: "content", value: [{ type: "text", text: "done" }] }, expected: true },
      { value: { type: "content", value: [{ type: "text" }] }, expected: false },
      { value: { type: "content", value: "done" }, expected: false },
      { value: { type: "json" }, expected: false },
      { value: { type: "unknown", value: "done" }, expected: false },
    ]

    for (const item of cases) {
      expect(Schema.is(ToolResultValue)(item.value)).toBe(item.expected)
    }
  })

  test("accepts canonical results with extra fields", () => {
    expect(Schema.is(ToolResultValue)({ type: "json", value: { ok: true }, metadata: { source: "tool" } })).toBe(true)
    expect(
      Schema.is(ToolResultValue)({
        type: "content",
        value: [{ type: "file", uri: "https://example.test/result.txt", mime: "text/plain", checksum: "abc" }],
        metadata: { source: "tool" },
      }),
    ).toBe(true)
  })

  test("fromResultValue encodes text results and falls back to String for non-JSON values", () => {
    const circular: Record<string, unknown> = {}
    circular.self = circular

    expect(ToolOutput.fromResultValue({ type: "text", value: "plain" })).toEqual({
      structured: {},
      content: [{ type: "text", text: "plain" }],
    })
    expect(ToolOutput.fromResultValue({ type: "text", value: { ok: true } })).toEqual({
      structured: {},
      content: [{ type: "text", text: '{"ok":true}' }],
    })
    expect(ToolOutput.fromResultValue({ type: "text", value: undefined })).toEqual({
      structured: {},
      content: [{ type: "text", text: "undefined" }],
    })
    expect(ToolOutput.fromResultValue({ type: "text", value: circular })).toEqual({
      structured: {},
      content: [{ type: "text", text: "[object Object]" }],
    })
  })
})

describe("AI.Usage", () => {
  test("subtractTokens clamps non-sensical breakdowns to zero", () => {
    // Defense against a provider reporting cached_tokens > prompt_tokens or
    // reasoning_tokens > completion_tokens — the negative would otherwise
    // round-trip through the pipeline and crash strict downstream schemas.
    expect(ProviderShared.subtractTokens(5, 3)).toBe(2)
    expect(ProviderShared.subtractTokens(5, 10)).toBe(0)
    expect(ProviderShared.subtractTokens(5, undefined)).toBe(5)
    expect(ProviderShared.subtractTokens(undefined, 3)).toBeUndefined()
    expect(ProviderShared.subtractTokens(undefined, undefined)).toBeUndefined()
  })

  test("sumTokens returns undefined only when every input is undefined", () => {
    expect(ProviderShared.sumTokens(1, 2, 3)).toBe(6)
    expect(ProviderShared.sumTokens(1, undefined, 3)).toBe(4)
    expect(ProviderShared.sumTokens(undefined, undefined, undefined)).toBeUndefined()
    expect(ProviderShared.sumTokens()).toBeUndefined()
  })

  it.effect("sseFraming maps decoder failures to AI errors", () =>
    Effect.gen(function* () {
      const error = yield* Framing.sseFraming(
        Stream.make(new TextEncoder().encode(`data: ${"x".repeat(10 * 1024 * 1024)}`)),
      ).pipe(Stream.runCollect, Effect.flip)

      expect(error).toBeInstanceOf(AIError)
      expect(error.reason._tag).toBe("InvalidProviderOutput")
    }),
  )

  it.effect("sseFraming ignores retry directives without ending the stream", () =>
    Effect.gen(function* () {
      const encoder = new TextEncoder()
      const frames = yield* Framing.sseFraming(
        Stream.make(
          encoder.encode("retry: 1000\n\n"),
          encoder.encode('data: {"first":true}\n\n'),
          encoder.encode("retry: 2000\n\n"),
          encoder.encode('data: {"second":true}\n\n'),
        ).pipe(Stream.rechunk(1)),
      ).pipe(Stream.runCollect)

      expect(Array.from(frames)).toEqual(['{"first":true}', '"#;
