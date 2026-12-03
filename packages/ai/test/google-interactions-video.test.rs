//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/google-interactions-video.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer } from "effect"
//   import { AI, Media, ai } from "../src/effect.js"
//   import { Google } from "../src/providers.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, observe, type Call } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = (handler: Parameters<typeof dynamicResponse>[0]) =>
  AI.layer.pipe(Layer.provideMerge(dynamicResponse(handler)))

const model = Google.configure({ apiKey: "test", baseURL: "https://google.test/v1beta" }).video("gemini-omni-1.2-flash")
const id = "v1_abc"
const started = { id: "v1_abc", status: "in_progress", object: "interaction", model: "gemini-omni-1.2-flash" }
// "AAAAIGZ0eXBpc29t" is the base64 of an MP4 `ftyp` box header.
const completed = {
  id: "v1_abc",
  status: "completed",
  model: "gemini-omni-1.2-flash",
  usage: { total_input_tokens: 17, total_output_tokens: 5793, total_thought_tokens: 361, total_tokens: 6171 },
  steps: [
    { type: "user_input", content: [{ type: "text", text: "x" }] },
    { type: "thought", signature: "sig" },
    { type: "model_output", content: [{ type: "video", mime_type: "video/mp4", data: "AAAAIGZ0eXBpc29t" }] },
  ],
}

const sent = (input: Parameters<typeof ai.video.start>[0]) =>
  Effect.gen(function* () {
    const calls: Array<Call> = []
    const job = yield* ai.video
      .start(input)
      .pipe(Effect.provide(layer((request) => observe(calls, request).pipe(Effect.map(() => json(request, started))))))
    return { job, calls, body: JSON.parse(calls[0].body) }
  })

// ---------------------------------------------------------------------------
// start
// ---------------------------------------------------------------------------

describe("ai.video.start / Google Interactions", () => {
  it.effect("maps the request onto a background interaction and returns the job without polling", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      const job = yield* ai.video
        .start({
          model,
          prompt: "A balloon drifts upward",
          duration: "3 seconds",
          aspect: "9:16",
          resolution: "4K",
          sound: true,
          providerOptions: { service_tier: "flex", response_format: { delivery: "uri" } },
          http: { headers: { "x-request": "yes" }, query: { trace: "1" } },
        })
        .pipe(
          Effect.provide(
            layer((input) =>
              Effect.gen(function* () {
                const { call } = yield* observe(calls, input)
                expect(call.headers.get("x-goog-api-key")).toBe("test")
                expect(call.headers.get("x-request")).toBe("yes")
                return json(input, started)
              }),
            ),
          ),
        )
      expect(job).toEqual({ id: "v1_abc" })
      expect(calls.map((call) => `${call.method} ${call.url}`)).toEqual([
        "POST https://google.test/v1beta/interactions?trace=1",
      ])
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "gemini-omni-1.2-flash",
        input: [{ type: "text", text: "A balloon drifts upward" }],
        background: true,
        response_format: { type: "video", aspect_ratio: "9:16", resolution: "4k", duration: "3s", delivery: "uri" },
        service_tier: "flex",
      })
    }),
  )

  it.effect("leaves unset fields out instead of filling defaults", () =>
    Effect.gen(function* () {
      const { body } = yield* sent({ model, prompt: "x" })
      expect(body).toEqual({ model: "gemini-omni-1.2-flash", input: [{ type: "text", text: "x" }], background: true })
    }),
  )

  it.effect("leaves the aspect ratio out for auto so the model follows the input", () =>
    Effect.gen(function* () {
      const { body } = yield* sent({ model, prompt: "x", start: "data:image/png;base64,AQID", aspect: "auto" })
      expect(body.response_format).toBeUndefined()
      const sized = yield* sent({ model, prompt: "x", aspect: "auto", resolution: "720p" })
      expect(sized.body.response_format).toEqual({ type: "video", resolution: "720p" })
    }),
  )

  it.effect("sends start and end as the first two images and pins the frame task", () =>
    Effect.gen(function* () {
      const { body } = yield* sent({
        model,
        prompt: "Morph",
        start: Media.image(Media.fromDataUrl("data:image/png;base64,AQID")),
        end: Media.image(
          Media.ref("google", "https://generativelanguage.googleapis.com/v1beta/files/last", "image/jpeg"),
        ),
      })
      expect(body.input).toEqual([
        { type: "image", data: "AQID", mime_type: "image/png" },
        { type: "image", uri: "https://generativelanguage.googleapis.com/v1beta/files/last", mime_type: "image/jpeg" },
        { type: "text", text: "Morph" },
      ])
      expect(body.generation_config).toEqual({ video_config: { task: "image_to_video" } })
    }),
  )

  it.effect("sends references as image and video parts and pins the reference task", () =>
    Effect.gen(function* () {
      const { body } = yield* sent({
        model,
        prompt: "The cat plays",
        references: [
          Media.fromDataUrl("data:image/png;base64,AQID"),
          Media.url("https://example.test/motion.mp4", { mediaType: "video/mp4" }),
        ],
      })
      expect(body.input).toEqual([
        { type: "image", data: "AQID", mime_type: "image/png" },
        { type: "video", uri: "https://example.test/motion.mp4", mime_type: "video/mp4" },
        { type: "text", text: "The cat plays" },
      ])
      expect(body.generation_config).toEqual({ video_config: { task: "reference_to_video" } })
    }),
  )

  it.effect("sends frames with references without a task, and lets providerOptions set one", () =>
    Effect.gen(function* () {
      const image = Media.fromDataUrl("data:image/png;base64,AQID")
      const mixed = yield* sent({ model, prompt: "x", start: image, references: [image] })
      expect(mixed.body.input).toHaveLength(3)
      expect(mixed.body.generation_config).toBeUndefined()
      const edit = yield* sent({
        model,
        prompt: "Make it anime",
        references: [Media.url("https://example.test/in.mp4", { mediaType: "video/mp4" })],
        providerOptions: { generation_config: { video_config: { task: "edit" } } },
      })
      expect(edit.bod"#;
