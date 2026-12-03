//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/promise.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { mkdtemp, readdir, rm } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import { join } from "node:path"
//   import { Effect, Layer, Schema } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { AIError, Media, Message } from "../src/effect.js"
//   import { SpeechEvent } from "../src/experimental.js"
//   import { RequestExecutor } from "../src/route.js"
//   import { AI } from "../src/index.js"
//   import { AssemblyAI, OpenAI, XAI } from "../src/providers.js"
//   import { handlerLayer, json } from "./lib/http.js"
//   import { finishChunk, toolCallChunk } from "./lib/openai-chunks.js"
//   import { sseEvents } from "./lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const openai = OpenAI.configure({ apiKey: "test", baseURL: "https://openai.test/v1" })
const xai = XAI.configure({ apiKey: "test", baseURL: "https://xai.test/v1" })
const assemblyai = AssemblyAI.configure({ apiKey: "test", baseURL: "https://assemblyai.test" }).transcription(
  "universal-2",
)
const audio = Media.url("https://audio.test/hello.mp3")

const chatBody = sseEvents(
  { choices: [{ delta: { content: "Hello" } }] },
  { choices: [{ delta: { content: " world" } }] },
  { choices: [{ delta: {}, finish_reason: "stop" }] },
)

/**
 * Executor layer that answers chat completions with SSE text, image generations with one base64 PNG, xAI video
 * requests with a pending submission that succeeds on the second poll, speech with raw audio or SSE audio deltas, OpenAI
 * transcription with JSON or SSE text deltas, AssemblyAI transcripts that complete on the second poll, and `slow.test`
 * chat completions that send one text delta and never finish.
 */
const executor = (seen: Array<string>) =>
  RequestExecutor.layer.pipe(
    Layer.provide(
      handlerLayer((input) =>
        Effect.gen(function* () {
          const web = yield* HttpClientRequest.toWeb(input.request).pipe(Effect.orDie)
          seen.push(web.url)
          if (web.url.endsWith("/images/generations"))
            return JSON.parse(input.text).stream === true
              ? input.respond(
                  sseEvents(
                    {
                      type: "image_generation.partial_image",
                      b64_json: "AQ==",
                      partial_image_index: 0,
                      output_format: "png",
                    },
                    { type: "image_generation.completed", b64_json: "AQID", output_format: "png" },
                  ),
                  { headers: { "content-type": "text/event-stream" } },
                )
              : input.respond(JSON.stringify({ data: [{ b64_json: "AQID" }], output_format: "png" }), {
                  headers: { "content-type": "application/json" },
                })
          if (web.url.startsWith("https://slow.test"))
            return input.respond(
              new ReadableStream({
                start: (controller) =>
                  controller.enqueue(
                    new TextEncoder().encode(
                      `data: ${JSON.stringify({ choices: [{ delta: { content: "Hello" } }] })}\n\n`,
                    ),
                  ),
              }),
              { headers: { "content-type": "text/event-stream" } },
            )
          if (web.url.endsWith("/chat/completions"))
            return input.respond(chatBody, { headers: { "content-type": "text/event-stream" } })
          if (web.url.endsWith("/audio/speech"))
            return JSON.parse(input.text).stream_format === "sse"
              ? input.respond(
                  sseEvents(
                    { type: "speech.audio.delta", audio: "AQI=" },
                    { type: "speech.audio.delta", audio: "Aw==" },
                    { type: "speech.audio.done", usage: { input_tokens: 4, output_tokens: 8, total_tokens: 12 } },
                  ),
                  { headers: { "content-type": "text/event-stream" } },
                )
              : input.respond(Uint8Array.from([1, 2, 3]), { headers: { "content-type": "audio/pcm" } })
          if (web.url.endsWith("/audio/transcriptions"))
            return input.text.includes('name="stream"')
              ? input.respond(
                  sseEvents(
                    { type: "transcript.text.delta", delta: "Hello" },
                    { type: "transcript.text.delta", delta: " there." },
                    { type: "transcript.text.done", text: "Hello there." },
                  ),
                  { headers: { "content-type": "text/event-stream" } },
                )
              : input.respond(JSON.stringify({ text: "Hello there." }), {
                  headers: { "content-type": "application/json" },
                })
          if (web.url.endsWith("/v2/transcript"))
            return input.respond(JSON.stringify({ id: "tr_1", status: "queued" }), {
              headers: { "content-type": "application/json" },
            })
          if (web.url.endsWith("/v2/transcript/tr_1")) {
            const polls = seen.filter((url) => url.endsWith("/v2/transcript/tr_1")).length
            return input.respond(
              JSON.stringify(
                polls === 1
                  ? { id: "tr_1", status: "processing" }
                  : { id: "tr_1", status: "completed", text: "Hello there." },
              ),
              { headers: { "content-type": "application/json" } },
            )
          }
          if (web.url.endsWith("/videos/generations"))
            return input.respond(JSON.stringify({ request_id: "req_1" }), {
              headers: { "content-type": "application/json" },
            })
          if (web.url.endsWith("/videos/req_1")) {
            const polls = seen.filter((url) => url.endsWith("/videos/req_1")).length
            return input.respond(
              JSON.stringify(
                polls === 1
                  ? { status: "pending", progress: 50 }
                  : { status: "done", video: { url: "https://vidgen.x.ai/out.mp4" } },
              ),
              { headers: { "content-type": "application/json" } },
            )
          }
          return input.respond(JSON.stringify({ error: { message: "not found" } }), {
            status: 404,
            headers: { "content-type": "application/json" },
          })
        }),
      ),
    ),
  )

describe("AI promise client", () => {
  test("generates text, images, and streams over one managed runtime, and queues images", async () => {
    const seen: Array<string> = []
    const ai = AI.make({ layer: executor(seen) })

    const request = ai.request({ model: openai.chat("gpt-4o-mini"), prompt: "Say hello." })
    const text = await ai.generate(request)
    expect(Message.text(text.message))"#;
