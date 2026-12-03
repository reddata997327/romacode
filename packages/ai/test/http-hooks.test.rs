//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/http-hooks.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { mkdtemp, rm } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import { join } from "node:path"
//   import { Effect, Layer } from "effect"
//   import { HttpClientRequest, HttpClientResponse } from "effect/http"
//   import { AI, AIError, StreamEvent, Media, Message, type FetchMiddleware } from "../src/index.js"
//   import { RequestExecutor } from "../src/route.js"
//   import { AssemblyAI, OpenAI, XAI } from "../src/providers.js"
//   import { handlerLayer } from "./lib/http.js"
//   import { sseEvents } from "./lib/sse.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Every Promise method that talks to a provider must send its requests through the caller's `middleware`. The
// Promise client runs the Effect API under `RequestExecutor.withMiddleware`, so this covers the Effect side too.
// Adding a method to the client fails "lists every method" until it is listed here: as a provider call, with a way to
// call it, or as a local helper.

const openai = OpenAI.configure({ apiKey: "test", baseURL: "https://openai.test/v1" })
const video = XAI.configure({ apiKey: "test", baseURL: "https://xai.test/v1" }).video("grok-imagine-video-1.5")
const transcription = AssemblyAI.configure({ apiKey: "test", baseURL: "https://assemblyai.test" }).transcription(
  "universal-2",
)
const audio = Media.bytes(Uint8Array.from([0x49, 0x44, 0x33, 1, 2, 3]), "audio/mpeg")
const image = openai.image("gpt-image-2")
const chat = { model: openai.chat("gpt-4o-mini"), prompt: "Hello" }

type Client = ReturnType<typeof AI.make>
type Call = (ai: Client, middleware: FetchMiddleware) => Promise<unknown> | AsyncIterable<unknown>

const providerCalls: Record<string, Call> = {
  generate: (ai, middleware) => ai.generate(chat, { middleware }),
  text: (ai, middleware) => ai.text(chat, { middleware }),
  object: (ai, middleware) => ai.object({ ...chat, schema: { type: "object" } }, { middleware }),
  stream: (ai, middleware) => ai.stream(chat, { middleware }),
  loop: (ai, middleware) => ai.loop(chat, { middleware }),
  compact: (ai, middleware) =>
    ai.compact(ai.request({ model: openai.responses("gpt-5"), prompt: "Hello" }), { middleware }),
  "image.generate": (ai, middleware) => ai.image.generate({ model: image, prompt: "A lighthouse" }, { middleware }),
  "image.stream": (ai, middleware) => ai.image.stream({ model: image, prompt: "A lighthouse" }, { middleware }),
  "image.start": (ai, middleware) => ai.image.start({ model: image, prompt: "A lighthouse" }, { middleware }),
  "image.status": (ai, middleware) => ai.image.status(image, "job", { middleware }),
  "image.result": (ai, middleware) => ai.image.result(image, "job", { middleware }),
  "image.cancel": (ai, middleware) => ai.image.cancel(image, "job", { middleware }),
  "decision.generate": (ai, middleware) =>
    ai.decision.generate(
      {
        model: openai.decision("gpt-6-luna"),
        input: "Is this a greeting? hello",
        questions: [{ name: "greeting", type: "choice", instructions: "Greeting?", choices: [{ value: true }] }],
      },
      { middleware },
    ),
  "embedding.generate": (ai, middleware) =>
    ai.embedding.generate({ model: openai.embedding("text-embedding-3-small"), values: ["hello"] }, { middleware }),
  "video.start": (ai, middleware) => ai.video.start({ model: video, prompt: "A balloon" }, { middleware }),
  "video.status": (ai, middleware) => ai.video.status(video, "job", { middleware }),
  "video.result": (ai, middleware) => ai.video.result(video, "job", { middleware }),
  "video.cancel": (ai, middleware) => ai.video.cancel(video, "job", { middleware }),
  "experimental.speech.generate": (ai, middleware) =>
    ai.experimental.speech.generate({ model: openai.speech("gpt-4o-mini-tts"), text: "Hello" }, { middleware }),
  "experimental.speech.stream": (ai, middleware) =>
    ai.experimental.speech.stream({ model: openai.speech("gpt-4o-mini-tts"), text: "Hello" }, { middleware }),
  "experimental.transcription.generate": (ai, middleware) =>
    ai.experimental.transcription.generate({ model: transcription, audio }, { middleware }),
  "experimental.transcription.stream": (ai, middleware) =>
    ai.experimental.transcription.stream({ model: transcription, audio }, { middleware }),
  "experimental.transcription.start": (ai, middleware) =>
    ai.experimental.transcription.start({ model: transcription, audio }, { middleware }),
  "experimental.transcription.resume": (ai, middleware) =>
    ai.experimental.transcription.resume(transcription, { transcriptID: "tr_1" }, { middleware }),
}

// No provider request of their own: request builders, local folds and asset helpers. Downloads use the asset's own
// `middleware` instead (see `Media.Asset`).
const local = [
  "run",
  "bytes",
  "base64",
  "materialize",
  "file",
  "write",
  "request",
  "collect",
  "canCompact",
  "image.request",
  "decision.request",
  "embedding.request",
  "video.request",
  "experimental.speech.request",
  "experimental.transcription.request",
  "dispose",
]

const methods = (value: object, prefix = ""): Array<string> =>
  Object.entries(value).flatMap(([key, entry]) => {
    if (typeof entry === "function") return [`${prefix}${key}`]
    if (typeof entry === "object" && entry !== null) return methods(entry, `${prefix}${key}.`)
    return []
  })

const settle = async (result: Promise<unknown> | AsyncIterable<unknown>) => {
  if (Symbol.asyncIterator in result) {
    for await (const _ of result) break
    return
  }
  await result
}

describe("fetch middleware", () => {
  test("lists every method", () => {
    const ai = AI.make()
    expect(methods(ai).toSorted()).toEqual([...Object.keys(providerCalls), ...local].toSorted())
  })

  for (const [name, call] of Object.entries(providerCalls))
    test(`${name} sends its requests through the caller's middleware`, async () => {
      const hooked: Array<string> = []
      const unhooked: Array<string> = []
      const ai = AI.make({
        layer: RequestExecutor.layer.pipe(
          Layer.provide(
            handlerLayer((input) =>
              Effect.sync(() => unhooked.push(input.request.url)).pipe(Effect.andThen(Effect.die("unhooked request"))),
            ),
          ),
        ),
      })
      // Answers 400 so the call stops at once: a transport failure would be retried.
      const middleware: FetchMiddleware = async (request) => {
        hooked.push(request.url)
        return new Response("{}", { status: 400 })
      }
      const error = await settle(call(ai, middleware)).then(
        () => undefined,
        (error: unknown) => error,
      )
     "#;
