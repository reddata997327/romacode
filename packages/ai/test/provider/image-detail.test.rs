//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/provider/image-detail.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Effect, Schema } from "effect"
//   import { ai, Media, Message } from "../../src/effect.js"
//   import { OpenAI, Azure, XAI } from "../../src/providers.js"
//   import { compileRequest } from "../../src/route/client.js"
//   import { it } from "../lib/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"for (const model of [
  OpenAI.configure({ apiKey: "test" }).responses("fixture"),
  Azure.configure({ apiKey: "test", resourceName: "test" }).responses("fixture"),
  XAI.configure({ apiKey: "test" }).responses("fixture"),
]) {
  it.effect(`${model.provider} preserves image detail through message serialization and lowering`, () =>
    Effect.gen(function* () {
      const details = [undefined, "low", "high", "auto"]
      const message = Message.user(
        details.map((detail) => ({
          type: "media",
          media: Media.url("https://example.com/image.png", { mediaType: "image/png" }),
          providerMetadata:
            detail === undefined ? undefined : { [model.route.providerMetadataKey ?? model.provider]: { detail } },
        })),
      )
      const codec = Schema.fromJsonString(Message)
      const prepared = yield* compileRequest(
        ai.request({
          model,
          messages: [Schema.decodeSync(codec)(Schema.encodeSync(codec)(message))],
        }),
      )
      expect(prepared.body.input[0].content).toEqual(
        details.map((detail) => ({
          type: "input_image",
          image_url: "https://example.com/image.png",
          detail,
        })),
      )
    }),
  )
}

it.effect("rejects malformed image detail instead of silently discarding it", () =>
  Effect.gen(function* () {
    const error = yield* compileRequest(
      ai.request({
        model: OpenAI.configure({ apiKey: "test" }).responses("fixture"),
        messages: [
          Message.user({
            type: "media",
            media: Media.url("https://example.com/image.png", { mediaType: "image/png" }),
            providerMetadata: { openai: { detail: 42 } },
          }),
        ],
      }),
    ).pipe(Effect.flip)
    expect(error.reason._tag).toBe("InvalidRequest")
  }),
)"#;
