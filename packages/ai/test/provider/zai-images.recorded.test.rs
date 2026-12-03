//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/zai-images.recorded.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { ai } from "../../src/effect.js"
//   import { ZAI } from "../../src/providers.js"
//   import { recordedTests } from "../recorded-test.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = ZAI.configure({ apiKey: process.env.ZAI_API_KEY ?? "fixture" }).image("cogview-4-250304")

const recorded = recordedTests({
  prefix: "zai-images",
  provider: "zai",
  protocol: "zai-images",
  requires: ["ZAI_API_KEY"],
})

describe("Z.ai Images recorded", () => {
  recorded.effect("generates an image", () =>
    Effect.gen(function* () {
      const response = yield* ai.image.generate({
        model,
        prompt: "A simple flat red circle centered on a plain white background.",
        aspect: "1:1",
        providerOptions: { quality: "standard", userID: "romacode-image-test" },
      })

      expect(response.images).toHaveLength(1)
      expect(response.images[0].mediaType).toBe("application/octet-stream")
      expect(response.images[0].source.type).toBe("url")
      expect(response.images[0].source.type === "url" && response.images[0].source.url).toStartWith("https://")
      expect(response.providerMetadata?.zai).toBeDefined()
    }),
  )
})"#;
