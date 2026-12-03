//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/minimax-images.recorded.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect } from "effect"
//   import { ai, Media } from "../../src/effect.js"
//   import { MiniMax } from "../../src/providers.js"
//   import { dimensions } from "../lib/image.js"
//   import { recordedTests } from "../recorded-test.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const model = MiniMax.configure({ apiKey: process.env.MINIMAX_API_KEY ?? "fixture" }).image("image-01")

const recorded = recordedTests({
  prefix: "minimax-images",
  provider: "minimax",
  protocol: "minimax-images",
  requires: ["MINIMAX_API_KEY"],
})

describe("MiniMax Images recorded", () => {
  recorded.effect("generates an image", () =>
    Effect.gen(function* () {
      const response = yield* ai.image.generate({
        model,
        prompt: "A simple flat red circle centered on a plain white background.",
        aspect: "1:1",
        resolution: "0.5K",
      })

      expect(response.images).toHaveLength(1)
      expect(response.images[0].mediaType).toMatch(/^image\/(jpeg|png)$/)
      expect(dimensions(yield* response.images[0].bytes())).toEqual({ width: 512, height: 512 })
      expect(response.providerMetadata?.minimax).toBeDefined()
    }),
  )

  recorded.effect("generates from a subject reference", () =>
    Effect.gen(function* () {
      const response = yield* ai.image.generate({
        model,
        prompt: "The same woman reading a book in a quiet library, soft window light.",
        // MiniMax's own documentation portrait.
        images: [
          Media.url(
            "https://cdn.hailuoai.com/prod/2025-08-12-17/video_cover/1754990600020238321-411603868533342214-cover.jpg",
          ),
        ],
        resolution: "0.5K",
      })

      expect(response.images).toHaveLength(1)
      expect(dimensions(yield* response.images[0].bytes())).toEqual({ width: 512, height: 512 })
    }),
  )
})"#;
