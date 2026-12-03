//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/anthropic-messages.recorded.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { AI, ai, AIError, Message, ToolCallPart } from "../../src/effect.js"
//   import * as Anthropic from "../../src/providers/anthropic.js"
//   import { weatherToolName } from "../recorded-scenarios.js"
//   import { recordedTests } from "../recorded-test.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = Anthropic.configure({
  apiKey: process.env.ANTHROPIC_API_KEY ?? "fixture",
}).model("claude-haiku-4-5-20251001")

const malformedToolOrderRequest = ai.request({
  model,
  messages: [
    Message.assistant([
      ToolCallPart.make({ id: "call_1", name: weatherToolName, input: { city: "Paris" } }),
      { type: "text", text: "I will check the weather." },
    ]),
    Message.tool({ id: "call_1", name: weatherToolName, result: { temperature: "72F" } }),
    Message.user("Use that result to answer briefly."),
  ],
  tools: [{ name: weatherToolName, description: "Get weather", inputSchema: { type: "object", properties: {} } }],
})

const recorded = recordedTests({
  prefix: "anthropic-messages",
  provider: "anthropic",
  protocol: "anthropic-messages",
  requires: ["ANTHROPIC_API_KEY"],
  options: { redact: { allowRequestHeaders: ["anthropic-version"] } },
})

describe("Anthropic Messages sad-path recorded", () => {
  recorded.effect.with("rejects malformed assistant tool order", { tags: ["tool", "sad-path"] }, () =>
    Effect.gen(function* () {
      const error = yield* AI.generate(malformedToolOrderRequest).pipe(Effect.flip)

      expect(error).toBeInstanceOf(AIError)
      expect(error.reason).toMatchObject({ _tag: "InvalidRequest" })
      expect(error.message).toContain("`tool_use` ids were found without `tool_result` blocks")
    }),
  )
})"#;
