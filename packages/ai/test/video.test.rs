//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/video.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Fiber, Layer, Stream } from "effect"
//   import * as TestClock from "effect/testing/TestClock"
//   import { AI, AIError, Media, ai } from "../src/effect.js"
//   import { XAI } from "../src/providers.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, observe, settle, type Call, type HandlerInput } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = (handler: Parameters<typeof dynamicResponse>[0]) =>
  AI.layer.pipe(Layer.provideMerge(dynamicResponse(handler)))

const xai = XAI.configure({ apiKey: "test", baseURL: "https://xai.test/v1" })
const model = xai.video("grok-imagine-video-1.5")
const done = { status: "done", video: { url: "https://vidgen.x.ai/out.mp4" } }

// ---------------------------------------------------------------------------
// start
// ---------------------------------------------------------------------------

describe("ai.video.start / xAI", () => {
  it.effect("maps the request onto xAI's body and returns the job without polling", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      const job = yield* ai.video
        .start({
          model,
          prompt: "Make the water crash down",
          start: Media.image(Media.fromDataUrl("data:image/png;base64,AQID")),
          end: "https://example.test/last.png",
          references: [
            Media.ref("xai", "file_1"),
            Media.url("https://example.test/voice.mp3", { mediaType: "audio/mpeg" }),
          ],
          duration: "10 seconds",
          aspect: "16:9",
          resolution: "720p",
          sound: false,
          providerOptions: { future_option: true },
          http: { headers: { "x-request": "yes" }, query: { trace: "1" } },
        })
        .pipe(
          Effect.provide(
            layer((input) =>
              Effect.gen(function* () {
                const { call } = yield* observe(calls, input)
                expect(call.headers.get("authorization")).toBe("Bearer test")
                expect(call.headers.get("x-request")).toBe("yes")
                return json(input, { request_id: "req_1" })
              }),
            ),
          ),
        )
      expect(job).toEqual({ id: "req_1" })
      expect(calls.map((call) => `${call.method} ${call.url}`)).toEqual([
        "POST https://xai.test/v1/videos/generations?trace=1",
      ])
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "grok-imagine-video-1.5",
        prompt: "Make the water crash down",
        image: { url: "data:image/png;base64,AQID" },
        last_frame: { url: "https://example.test/last.png" },
        reference_images: [{ file_id: "file_1" }],
        reference_audios: [{ url: "https://example.test/voice.mp3" }],
        duration: 10,
        aspect_ratio: "16:9",
        resolution: "720p",
        generate_audio: false,
        future_option: true,
      })
    }),
  )

  it.effect("leaves aspect out for auto when a start image sets the shape, and sends it otherwise", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* Effect.gen(function* () {
        yield* ai.video.start({ model, prompt: "x", start: "https://example.test/first.png", aspect: "auto" })
        yield* ai.video.start({ model, prompt: "x", aspect: "auto" })
      }).pipe(
        Effect.provide(
          layer((input) => observe(calls, input).pipe(Effect.map(() => json(input, { request_id: "req_1" })))),
        ),
      )
      expect(calls.map((call) => JSON.parse(call.body).aspect_ratio)).toEqual([undefined, "auto"])
    }),
  )

  it.effect("sends a native source video to edits or extensions through providerOptions.mode", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      const video = { url: "https://example.test/in.mp4" }
      yield* Effect.gen(function* () {
        yield* ai.video.start({ model, prompt: "brighter", providerOptions: { mode: "edit", video } })
        yield* ai.video.start({ model, prompt: "keep going", providerOptions: { mode: "extend", video } })
      }).pipe(
        Effect.provide(
          layer((input) => observe(calls, input).pipe(Effect.map(() => json(input, { request_id: "req_2" })))),
        ),
      )
      expect(calls.map((call) => call.url)).toEqual([
        "https://xai.test/v1/videos/edits",
        "https://xai.test/v1/videos/extensions",
      ])
      expect(calls.map((call) => JSON.parse(call.body))).toEqual([
        { model: "grok-imagine-video-1.5", prompt: "brighter", video },
        { model: "grok-imagine-video-1.5", prompt: "keep going", video },
      ])
    }),
  )

  it.effect("rejects reference videos, which xAI has no field for, before sending", () =>
    Effect.gen(function* () {
      const error = yield* ai.video
        .start({
          model,
          prompt: "x",
          references: [Media.url("https://example.test/motion.mp4", { mediaType: "video/mp4" })],
        })
        .pipe(Effect.flip)
      expect(error.reason._tag).toBe("UnsupportedOperation")
      expect(error.message).toContain("reference video")
    }).pipe(Effect.provide(layer(() => Effect.die("an unsupported reference reached the network")))),
  )

  it.effect("rejects start and end frames that are known not to be images before sending", () =>
    Effect.gen(function* () {
      const video = yield* ai.video.start({ model, prompt: "x", start: "data:video/mp4;base64,AAAA" }).pipe(Effect.flip)
      expect(video.reason._tag).toBe("InvalidRequest")
      expect(video.message).toContain("expected an image, got video/mp4")
      const audio = yield* ai.video
        .start({ model, prompt: "x", end: Media.url("https://example.test/a.mp3", { mediaType: "audio/mpeg" }) })
        .pipe(Effect.flip)
      expect(audio.reason._tag).toBe("InvalidRequest")
    }).pipe(Effect.provide(layer(() => Effect.die("a non-image frame reached the network")))),
  )

  it.effect("Media.image throws a typed AIError for a known non-image", () =>
    Effect.sync(() => {
      expect(() => Media.image("data:video/mp4;base64,AAAA")).toThrow(AIError)
      expect(() => Media.image("data:video/mp4;base64,AAAA")).toThrow("expected an image, got video/mp4")
    }),
  )

  it.effect("sends frames whose type it can't tell, like URLs and provider file references", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      yield* ai.video
   "#;
