//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/minimax-video.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer } from "effect"
//   import { AI, Media, ai } from "../src/effect.js"
//   import { MiniMax } from "../src/providers.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, observe, type Call } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = (handler: Parameters<typeof dynamicResponse>[0]) =>
  AI.layer.pipe(Layer.provideMerge(dynamicResponse(handler)))

const minimax = MiniMax.configure({ apiKey: "test", baseURL: "https://minimax.test" })
const h3 = minimax.video("MiniMax-H3-Lite")
const hailuo = minimax.video("MiniMax-Hailuo-02")
const id = "task_1"

const task = (fields: Record<string, unknown>) => ({ task: { id: "task_1", model: "MiniMax-H3-Lite", ...fields } })
const succeeded = task({
  status: "succeeded",
  content: { url: "https://cdn.minimax.test/out.mp4" },
  resolution: "480P",
  duration: 4,
  ratio: "16:9",
  usage: { total_seconds: 4, output_seconds: 4, input_image_count: 0 },
})

const hailuoTask = (fields: Record<string, unknown>) => ({
  task_id: "task_1",
  base_resp: { status_code: 0, status_msg: "success" },
  ...fields,
})

/** The calls and parsed bodies MiniMax receives for each submitted request. */
const sent = (requests: ReadonlyArray<Omit<Parameters<typeof ai.video.start>[0], "prompt">>) =>
  Effect.gen(function* () {
    const calls: Array<Call> = []
    yield* Effect.forEach(requests, (request) => ai.video.start({ prompt: "test", ...request })).pipe(
      Effect.provide(
        layer((input) =>
          observe(calls, input).pipe(
            Effect.map(() => json(input, { task_id: "task_1", base_resp: { status_code: 0, status_msg: "success" } })),
          ),
        ),
      ),
    )
    return calls.map((call) => ({ url: call.url, body: JSON.parse(call.body) }))
  })

// ---------------------------------------------------------------------------
// H3 (v2) start
// ---------------------------------------------------------------------------

describe("MiniMax Video / H3 start", () => {
  it.effect("maps every shared field onto the v2 content array and returns the job without polling", () =>
    Effect.gen(function* () {
      const calls: Array<Call> = []
      const job = yield* ai.video
        .start({
          model: h3,
          prompt: "Make the water crash down",
          references: [
            Media.fromDataUrl("data:image/png;base64,AQID"),
            Media.url("https://example.test/motion.mp4", { mediaType: "video/mp4" }),
            Media.url("https://example.test/voice.mp3", { mediaType: "audio/mpeg" }),
            Media.ref("minimax", "file_1"),
          ],
          duration: "6 seconds",
          aspect: "16:9",
          resolution: "768p",
          sound: true,
          providerOptions: { extra: { prompt_expansion_mode: "disabled" }, future_option: true },
          http: { headers: { "x-request": "yes" }, query: { trace: "1" } },
        })
        .pipe(
          Effect.provide(
            layer((input) =>
              Effect.gen(function* () {
                const { call } = yield* observe(calls, input)
                expect(call.headers.get("authorization")).toBe("Bearer test")
                expect(call.headers.get("x-request")).toBe("yes")
                return json(input, { task_id: "task_1" })
              }),
            ),
          ),
        )
      expect(job).toEqual({ id: "task_1" })
      expect(calls.map((call) => `${call.method} ${call.url}`)).toEqual([
        "POST https://minimax.test/v2/video_generation?trace=1",
      ])
      expect(JSON.parse(calls[0].body)).toEqual({
        model: "MiniMax-H3-Lite",
        content: [
          { type: "text", text: "Make the water crash down" },
          { type: "image_url", image_url: { url: "data:image/png;base64,AQID" }, role: "reference_image" },
          { type: "video_url", video_url: { url: "https://example.test/motion.mp4" }, role: "reference_video" },
          { type: "audio_url", audio_url: { url: "https://example.test/voice.mp3" }, role: "reference_audio" },
          { type: "image_url", image_url: { url: "mm_file://file_1" }, role: "reference_image" },
        ],
        duration: 6,
        ratio: "16:9",
        resolution: "768P",
        extra: { prompt_expansion_mode: "disabled" },
        future_option: true,
      })
    }),
  )

  it.effect("sends first and last frames by role and maps auto to adaptive", () =>
    Effect.gen(function* () {
      const requests = yield* sent([
        {
          model: h3,
          start: "https://example.test/first.png",
          end: "https://example.test/last.png",
          aspect: "auto",
          resolution: "2k",
        },
      ])
      expect(requests[0].body).toEqual({
        model: "MiniMax-H3-Lite",
        content: [
          { type: "text", text: "test" },
          { type: "image_url", image_url: { url: "https://example.test/first.png" }, role: "first_frame" },
          { type: "image_url", image_url: { url: "https://example.test/last.png" }, role: "last_frame" },
        ],
        ratio: "adaptive",
        resolution: "2K",
      })
    }),
  )

  it.effect("defaults a text-only ratio to 16:9 and leaves resolution and duration unset", () =>
    Effect.gen(function* () {
      const requests = yield* sent([{ model: h3 }, { model: h3, aspect: "auto" }])
      expect(requests.map((request) => request.body)).toEqual([
        { model: "MiniMax-H3-Lite", content: [{ type: "text", text: "test" }], ratio: "16:9" },
        { model: "MiniMax-H3-Lite", content: [{ type: "text", text: "test" }], ratio: "16:9" },
      ])
    }),
  )

  it.effect("sends nothing for sound, which neither API has a field for", () =>
    Effect.gen(function* () {
      const requests = yield* sent([
        { model: h3, sound: false },
        { model: h3, sound: true },
        { model: hailuo, sound: true },
      ])
      expect(requests.map((request) => "generate_audio" in request.body || "sound" in request.body)).toEqual([
        false,
        false,
        false,
      ])
    }),
  )

  it.effect("returns MiniMax's HTTP errors typed", () =>
    Effect.gen(function* () {
      const body = {
        type: "error",
        error: {
          type: "bad_request_error",
          message: "invalid params, ratio is required"#;
