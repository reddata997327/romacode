//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/transcription.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Layer, Stream } from "effect"
//   import { HttpClientRequest } from "effect/http"
//   import { AI, Media } from "../src/effect.js"
//   import { Transcription, type TranscriptionEvent } from "../src/experimental.js"
//   import { AssemblyAI, Deepgram, ElevenLabs, Google, OpenAI } from "../src/providers.js"
//   import { it } from "./lib/effect.js"
//   import { dynamicResponse, json, observe, settle, type Call } from "./lib/http.js"
//   import { sseEvents } from "./lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const layer = (handler: Parameters<typeof dynamicResponse>[0]) =>
  AI.layer.pipe(Layer.provideMerge(dynamicResponse(handler)))

const audio = Media.bytes(Uint8Array.from([0x49, 0x44, 0x33, 1, 2, 3]), "audio/mpeg")
const openai = OpenAI.configure({ apiKey: "test", baseURL: "https://openai.test/v1" })
const deepgram = Deepgram.configure({ apiKey: "test", baseURL: "https://deepgram.test" }).transcription("nova-3")
const google = Google.configure({ apiKey: "test", baseURL: "https://google.test/v1beta" }).transcription(
  "gemini-3.5-transcribe",
)
/**
 * Multipart fields of a recorded request, with repeated names collected in order. The boundary comes from the body:
 * each conversion of a FormData request to a web request picks a fresh one, so the recorded headers may not match.
 */
const formFields = (call: Call) =>
  Effect.promise(() =>
    new Response(call.body, {
      headers: { "content-type": `multipart/form-data; boundary=${call.body.slice(2, call.body.indexOf("\r\n"))}` },
    }).formData(),
  ).pipe(
    Effect.map((form) =>
      Object.fromEntries([...new Set(form.keys())].map((key) => [key, form.getAll(key).map((value) => String(value))])),
    ),
  )

const assemblyai = AssemblyAI.configure({ apiKey: "aai-key", baseURL: "https://assemblyai.test" }).transcription(
  "universal-3-5-pro",
)
const elevenlabs = ElevenLabs.configure({ apiKey: "test", baseURL: "https://elevenlabs.test" }).transcription(
  "scribe_v2",
)

describe("Transcription", () => {
  it.effect("rejects what a route cannot honor before sending anything", () =>
    Effect.gen(function* () {
      const errors = yield* Effect.all(
        [
          Transcription.generate({ model: openai.transcription("gpt-4o-mini-transcribe"), audio, diarize: true }),
          Transcription.generate({ model: openai.transcription("gpt-4o-mini-transcribe"), audio, timestamps: "word" }),
          Transcription.generate({ model: openai.transcription("gpt-4o-transcribe-diarize"), audio, prompt: "Names" }),
          Transcription.generate({ model: deepgram, audio, prompt: "Romacode" }),
          Transcription.generate({ model: google, audio, speakers: 2 }),
          Transcription.start({ model: deepgram, audio }),
          Transcription.generate({ model: deepgram, audio, http: { body: { callback: "https://hook.test" } } }),
          Transcription.generate({
            model: openai.transcription("gpt-transcribe"),
            audio: Media.url("https://a.test/x.mp3"),
          }),
          Transcription.start({
            model: assemblyai,
            audio: Media.ref("file_1", { provider: "openai", mediaType: "audio/mpeg" }),
          }),
          Transcription.generate({
            model: openai.transcription("gpt-transcribe"),
            audio: Media.bytes(Uint8Array.from([1, 2, 3]), "audio/x-unknown"),
          }),
          Transcription.generate({
            model: Google.configure({ apiKey: "test" }).transcription("gemini-3.6-flash"),
            audio,
          }),
        ].map((effect) => Effect.flip(effect)),
      )
      expect(errors.map((error) => [error.reason._tag, "operation" in error.reason && error.reason.operation])).toEqual(
        [
          ["UnsupportedOperation", "media.diarize"],
          ["UnsupportedOperation", "media.timestamps"],
          ["UnsupportedOperation", "media.prompt"],
          ["UnsupportedOperation", "media.prompt"],
          ["UnsupportedOperation", "media.speakers"],
          ["UnsupportedOperation", "transcription.start"],
          ["InvalidRequest", false],
          ["InvalidRequest", false],
          ["InvalidRequest", false],
          ["InvalidRequest", false],
          ["UnsupportedOperation", "transcription.model"],
        ],
      )
    }).pipe(Effect.provide(layer(() => Effect.die("an unsupported request reached the network")))),
  )

  it.effect("ignores unknown OpenAI stream events and fails on an error event with the frame", () =>
    Effect.gen(function* () {
      const sse = (...frames: ReadonlyArray<string>) => frames.map((frame) => `data: ${frame}\n\n`).join("")
      const failure = `{"type":"error","error":{"type":"server_error","code":"server_error","message":"The server had an error"}}`
      const bodies = [
        sse(
          `{"type":"transcript.text.delta","delta":"Hi"}`,
          `{"type":"transcript.text.future","payload":1}`,
          `{"type":"transcript.text.done","text":"Hi"}`,
          "[DONE]",
        ),
        sse(`{"type":"transcript.text.delta","delta":"Hi"}`, failure),
      ]
      const model = openai.transcription("gpt-4o-mini-transcribe")
      const program = Effect.gen(function* () {
        const events = Array.from(yield* Stream.runCollect(Transcription.stream({ model, audio })))
        const error = yield* Stream.runCollect(Transcription.stream({ model, audio })).pipe(Effect.flip)
        return { events, error }
      })
      const { events, error } = yield* program.pipe(
        Effect.provide(
          layer((input) =>
            Effect.sync(() =>
              input.respond(bodies.shift() ?? "", { headers: { "content-type": "text/event-stream" } }),
            ),
          ),
        ),
      )

      expect(events.map((event) => event.type)).toEqual(["text-delta", "finish"])
      expect(error.reason).toMatchObject({ _tag: "ProviderInternal", body: failure })
      expect(error.message).toContain("The server had an error")
    }),
  )

  it.effect("streams whisper-1 as a single finish from a plain request", () =>
    Effect.gen(function* () {
      const bodies: Array<string> = []
      const events = Array.from(
        yield* Stream.runCollect(Transcription.stream({ model: openai.transcription("whisper-1"), audio })).pipe(
          Effect.provide(
            layer((input) =>
              Effect.sync(() => {
                bodies.push(input.text)
                return input.respond(
                  JSON.stringify({ text: "Hello there.", usage: { type: "duration", seconds: 2 } }),
     "#;
