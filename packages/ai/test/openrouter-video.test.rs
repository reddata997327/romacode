//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/openrouter-video.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer, Stream } from "effect"
//   import { AI, Media, ai } from "../src/effect.js"
//   import { OpenRouter } from "../src/providers.js"
//   import { RequestExecutor, type HttpMiddleware } from "../src/route.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, observe, type Call, type HandlerInput } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = (handler: Parameters<typeof dynamicResponse>[0]) =>
  AI.layer.pipe(Layer.provideMerge(dynamicResponse(handler)))

const openrouter = OpenRouter.configure({ apiKey: "test", baseURL: "https://openrouter.test/api/v1" })
const model = openrouter.video("x-ai/grok-imagine-video-1.5-lite")
const id = "gen-vid-1-abc"
const started = (input: HandlerInput) =>
  json(input, {
    id: "gen-vid-1-abc",
    polling_url: "https://openrouter.test/api/v1/videos/gen-vid-1-abc",
    status: "pending",
  })
const completed = {
  id: "gen-vid-1-abc",
  generation_id: "gen-vid-1-abc",
  status: "completed",
  unsigned_urls: ["https://openrouter.test/api/v1/videos/gen-vid-1-abc/content?index=0"],
  usage: { cost: 0.03, is_byok: false },
  expires_at: 1794633487,
}

const record = (calls: Array<Call>) => layer((input) => observe(calls, input).pipe(Effect.map(() => started(input))))

describe("ai.video.start / OpenRouter", () => {
  it.effect("maps the request onto OpenRouter's body and returns the job without polling", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      const job = yield* ai.video
        .start({
          model,
          prompt: "A red balloon floats up",
          start: Media.image(Media.fromDataUrl("data:image/png;base64,AQID")),
          end: "https://example.test/last.png",
          duration: "6 seconds",
          aspect: "16:9",
          resolution: "4k",
          sound: false,
          providerOptions: {
            provider: { only: ["seed"], options: { seed: { watermark: false } } },
            seed: 7,
          },
        })
        .pipe(Effect.provide(record(calls)))
      expect(job).toEqual({ id: "gen-vid-1-abc" })
      expect(calls.map((call) => `${call.method} ${call.url}`)).toEqual(["POST https://openrouter.test/api/v1/videos"])
      expect(calls[0].headers.get("authorization")).toBe("Bearer test")
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "x-ai/grok-imagine-video-1.5-lite",
        prompt: "A red balloon floats up",
        frame_images: [
          { type: "image_url", image_url: { url: "data:image/png;base64,AQID" }, frame_type: "first_frame" },
          { type: "image_url", image_url: { url: "https://example.test/last.png" }, frame_type: "last_frame" },
        ],
        duration: 6,
        aspect_ratio: "16:9",
        resolution: "4K",
        generate_audio: false,
        provider: { only: ["seed"], options: { seed: { watermark: false } } },
        seed: 7,
      })
    }),
  )

  it.effect("sends image, video and audio references by kind and leaves aspect out for auto", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* ai.video
        .start({
          model,
          prompt: "x",
          aspect: "auto",
          references: [
            Media.fromDataUrl("data:image/png;base64,AQID"),
            Media.url("https://example.test/motion.mp4", { mediaType: "video/mp4" }),
            Media.url("https://example.test/voice.mp3", { mediaType: "audio/mpeg" }),
          ],
        })
        .pipe(Effect.provide(record(calls)))
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "x-ai/grok-imagine-video-1.5-lite",
        prompt: "x",
        input_references: [
          { type: "image_url", image_url: { url: "data:image/png;base64,AQID" } },
          { type: "video_url", video_url: { url: "https://example.test/motion.mp4" } },
          { type: "audio_url", audio_url: { url: "https://example.test/voice.mp3" } },
        ],
      })
    }),
  )

  it.effect("sends a start frame and references together", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* ai.video
        .start({
          model,
          prompt: "x",
          start: "https://example.test/first.png",
          references: ["https://example.test/style.png"],
        })
        .pipe(Effect.provide(record(calls)))
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "x-ai/grok-imagine-video-1.5-lite",
        prompt: "x",
        frame_images: [
          { type: "image_url", image_url: { url: "https://example.test/first.png" }, frame_type: "first_frame" },
        ],
        input_references: [{ type: "image_url", image_url: { url: "https://example.test/style.png" } }],
      })
    }),
  )

  it.effect("passes a previous job through to edit or extend it", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* ai.video
        .start({ model, prompt: "keep going", providerOptions: { previous_job_id: "gen-vid-1-prev" } })
        .pipe(Effect.provide(record(calls)))
      expect(JSON.parse(calls[0].body)).toMatchObject({ previous_job_id: "gen-vid-1-prev" })
    }),
  )

  it.effect("rejects what OpenRouter can't use before sending", () =>
    Effect.gen(function* () {
      const inline = yield* ai.video
        .start({ model, prompt: "x", references: [Media.bytes(Uint8Array.from([0, 0, 0]), "video/mp4")] })
        .pipe(Effect.flip)
      expect(inline.reason._tag).toBe("UnsupportedOperation")
      expect(inline.message).toContain("only takes reference video as http(s) URLs")

      const audio = yield* ai.video
        .start({ model, prompt: "x", references: [Media.bytes(Uint8Array.from([0x49, 0x44, 0x33]), "audio/mpeg")] })
        .pipe(Effect.flip)
      expect(audio.reason._tag).toBe("UnsupportedOperation")
      expect(audio.message).toContain("only takes reference audio as http(s) URLs")
    }).pipe(Effect.provide(layer(() => Effect.die("an unsupported request reached the network")))),
  )
})

describe("ai.video.status / result / cancel / OpenRouter", () => {
  it.effect("maps OpenRouter statuses, keeping unknown ones running", () =>
    Effect.gen(function* () {
      const statuses = yield* Effect.forEach(
        ["pending", "in_progress", "completed", "failed", "cancelled", "expired", "warming_up"],
        (status) =>
          ai.video
            .status(model, id)
            .pi"#;
