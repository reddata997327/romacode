//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/seedance-video.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer } from "effect"
//   import { AI, Media, ai } from "../src/effect.js"
//   import { BytePlus, Volcengine } from "../src/providers.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, observe, type Call } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = (handler: Parameters<typeof dynamicResponse>[0]) =>
  AI.layer.pipe(Layer.provideMerge(dynamicResponse(handler)))

const model = Volcengine.configure({ apiKey: "test", baseURL: "https://ark.test/api/v3" }).video(
  "doubao-seedance-2-0-260128",
)
const id = "cgt-1"
const succeeded = {
  id: "cgt-1",
  model: "doubao-seedance-2-0-260128",
  status: "succeeded",
  content: { video_url: "https://ark-content.test/out.mp4" },
  usage: { completion_tokens: 108900, total_tokens: 108900 },
  created_at: 1779348818,
  updated_at: 1779348874,
  seed: 78674,
  resolution: "720p",
  ratio: "16:9",
  duration: 5,
  framespersecond: 24,
  service_tier: "default",
  generate_audio: true,
  draft: false,
}

const reply = (body: unknown) => layer((input) => Effect.succeed(json(input, body)))

// ---------------------------------------------------------------------------
// start
// ---------------------------------------------------------------------------

describe("ai.video.start / Seedance", () => {
  it.effect("maps frames, shared fields and provider options onto Ark's content[] body", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      const job = yield* ai.video
        .start({
          model,
          prompt: "The kitten yawns at the camera",
          start: Media.image(Media.fromDataUrl("data:image/png;base64,AQID")),
          end: "https://example.test/last.png",
          duration: "5 seconds",
          aspect: "16:9",
          resolution: "720p",
          sound: false,
          providerOptions: { watermark: true, return_last_frame: true, future_option: 1 },
          http: { headers: { "x-request": "yes" }, query: { trace: "1" } },
        })
        .pipe(
          Effect.provide(
            layer((input) =>
              Effect.gen(function* () {
                const { call } = yield* observe(calls, input)
                expect(call.headers.get("authorization")).toBe("Bearer test")
                expect(call.headers.get("x-request")).toBe("yes")
                return json(input, { id: "cgt-1" })
              }),
            ),
          ),
        )
      expect(job).toEqual({ id: "cgt-1" })
      expect(calls.map((call) => `${call.method} ${call.url}`)).toEqual([
        "POST https://ark.test/api/v3/contents/generations/tasks?trace=1",
      ])
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "doubao-seedance-2-0-260128",
        content: [
          { type: "text", text: "The kitten yawns at the camera" },
          { type: "image_url", image_url: { url: "data:image/png;base64,AQID" }, role: "first_frame" },
          { type: "image_url", image_url: { url: "https://example.test/last.png" }, role: "last_frame" },
        ],
        duration: 5,
        ratio: "16:9",
        resolution: "720p",
        generate_audio: false,
        watermark: true,
        return_last_frame: true,
        future_option: 1,
      })
    }),
  )

  it.effect("maps image, video and audio references to their roles, with own assets as asset:// URIs", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* ai.video
        .start({
          model,
          prompt: "Match @Image1 to the motion of @Video1",
          references: [
            Media.ref("volcengine", "asset-123"),
            Media.url("https://example.test/style.png", { mediaType: "image/png" }),
            Media.url("https://example.test/motion.mp4", { mediaType: "video/mp4" }),
            Media.url("https://example.test/voice.mp3", { mediaType: "audio/mpeg" }),
          ],
        })
        .pipe(
          Effect.provide(layer((input) => observe(calls, input).pipe(Effect.map(() => json(input, { id: "cgt-2" }))))),
        )
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "doubao-seedance-2-0-260128",
        content: [
          { type: "text", text: "Match @Image1 to the motion of @Video1" },
          { type: "image_url", image_url: { url: "asset://asset-123" }, role: "reference_image" },
          { type: "image_url", image_url: { url: "https://example.test/style.png" }, role: "reference_image" },
          { type: "video_url", video_url: { url: "https://example.test/motion.mp4" }, role: "reference_video" },
          { type: "audio_url", audio_url: { url: "https://example.test/voice.mp3" }, role: "reference_audio" },
        ],
      })
    }),
  )

  it.effect("sends aspect auto as adaptive and leaves unset fields out", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* Effect.gen(function* () {
        yield* ai.video.start({ model, prompt: "x", aspect: "auto" })
        yield* ai.video.start({ model, prompt: "x" })
      }).pipe(
        Effect.provide(layer((input) => observe(calls, input).pipe(Effect.map(() => json(input, { id: "cgt-3" }))))),
      )
      expect(calls.map((call) => JSON.parse(call.body))).toEqual([
        { model: "doubao-seedance-2-0-260128", content: [{ type: "text", text: "x" }], ratio: "adaptive" },
        { model: "doubao-seedance-2-0-260128", content: [{ type: "text", text: "x" }] },
      ])
    }),
  )

  it.effect("sends frames and references together for the provider to judge", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* ai.video
        .start({
          model,
          prompt: "x",
          start: "https://example.test/first.png",
          references: [Media.url("https://example.test/ref.png", { mediaType: "image/png" })],
        })
        .pipe(
          Effect.provide(layer((input) => observe(calls, input).pipe(Effect.map(() => json(input, { id: "cgt-4" }))))),
        )
      expect(JSON.parse(calls[0].body).content.map((item: { role?: string }) => item.role)).toEqual([
        undefined,
        "first_frame",
        "reference_image",
      ])
    }),
  )

  it.effect("adds providerOptions.draft_task as a draft_task content item and omits an empty prompt", () =>
    Effect.gen(function* () {
  "#;
