//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/openai-responses-images.recorded.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { ai, StreamEvent, Message } from "../../src/effect.js"
//   import { OpenAI } from "../../src/providers.js"
//   import { recordedTests } from "../recorded-test.js"
//   import { generateResponse } from "../lib/response.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const openai = OpenAI.configure({
  apiKey: process.env.OPENAI_API_KEY ?? "fixture",
})

const recorded = recordedTests({
  prefix: "openai-responses-images",
  provider: "openai",
  protocol: "openai-responses",
  requires: ["OPENAI_API_KEY"],
})

describe("OpenAI Responses image generation recorded", () => {
  recorded.effect("generates and edits an image with the hosted tool", () =>
    Effect.gen(function* () {
      const initial = Message.user("Generate a simple flat black triangle centered on a plain white background.")
      const tools = [
        OpenAI.imageGeneration({
          action: "auto",
          quality: "low",
          size: "1024x1024",
          outputFormat: "jpeg",
          outputCompression: 10,
          partialImages: 0,
        }),
      ]
      const response = yield* generateResponse(
        ai.request({
          model: openai.responses("gpt-5-mini"),
          messages: [initial],
          tools,
          toolChoice: { type: "tool", name: "image_generation" },
        }),
      )

      const result = response.events.find((event) => event.type === "tool-result")
      expect(result).toBeDefined()
      expect(result?.providerExecuted).toBe(true)
      expect(result?.result.type).toBe("content")
      if (result?.result.type !== "content") return
      expect(result.result.value).toHaveLength(1)
      expect(result.result.value[0]?.type).toBe("file")
      if (result.result.value[0]?.type !== "file") return
      expect(result.result.value[0].mime).toBe("image/jpeg")
      expect(result.result.value[0].uri.startsWith("data:image/jpeg;base64,")).toBe(true)

      const edited = yield* generateResponse(
        ai.request({
          model: openai.responses("gpt-5-mini"),
          messages: [initial, response.message, Message.user("Now make the triangle blue.")],
          tools,
          toolChoice: { type: "tool", name: "image_generation" },
        }),
      )
      const editedResult = edited.events.find((event) => event.type === "tool-result")
      expect(editedResult?.result.type).toBe("content")
      if (editedResult?.result.type !== "content") return
      expect(editedResult.result.value[0]?.type).toBe("file")
    }),
  )
})"#;
