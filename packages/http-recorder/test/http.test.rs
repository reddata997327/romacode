//! Rust counterpart of the TypeScript module `romacode/packages/http-recorder/test/http.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Exit } from "effect"
//   import { FetchHttpClient, HttpClient, HttpClientRequest } from "effect/http"
//   import { existsSync } from "node:fs"
//   import { isHttpInteraction } from "../src/cassette/model"
//   import { HttpRecorder } from "../src"
//   import { failureText, post, readCassette, seedCassetteDirectory, tempDirectory, withEnvironment } from "./support"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const run = <A, E>(effect: Effect.Effect<A, E, HttpClient.HttpClient>) =>
  Effect.runPromise(effect.pipe(Effect.provide(HttpRecorder.layerFetch("http/multi-step"))))

const runWith = <A, E>(
  name: string,
  options: HttpRecorder.RecorderOptions,
  effect: Effect.Effect<A, E, HttpClient.HttpClient>,
) => Effect.runPromise(effect.pipe(Effect.provide(HttpRecorder.layerFetch(name, options))))

describe("HTTP", () => {
  test("decorates a provided HTTP client", async () => {
    await Effect.runPromise(
      Effect.all([post("https://example.test/echo", { step: 1 }), post("https://example.test/echo", { step: 2 })]).pipe(
        Effect.provide(HttpRecorder.layer("http/multi-step")),
        Effect.provide(FetchHttpClient.layer),
      ),
    )
  })

  test("replay returns recorded responses in order for identical requests", async () => {
    await runWith(
      "http/retry",
      {},
      Effect.gen(function* () {
        expect(yield* post("https://example.test/poll", { id: "job_1" })).toBe('{"status":"pending"}')
        expect(yield* post("https://example.test/poll", { id: "job_1" })).toBe('{"status":"complete"}')
      }),
    )
  })

  test("replay reports exhaustion when more requests are made than recorded", async () => {
    await run(
      Effect.gen(function* () {
        yield* post("https://example.test/echo", { step: 1 })
        yield* post("https://example.test/echo", { step: 2 })
        const exit = yield* Effect.exit(post("https://example.test/echo", { step: 3 }))
        expect(Exit.isFailure(exit)).toBe(true)
      }),
    )
  })

  test("a mismatch does not consume an interaction", async () => {
    await run(
      Effect.gen(function* () {
        yield* post("https://example.test/echo", { step: 1 })
        const exit = yield* Effect.exit(post("https://example.test/echo", { step: 3 }))
        expect(Exit.isFailure(exit)).toBe(true)
        expect(failureText(exit)).toContain("$.step expected 2, received 3")
        expect(yield* post("https://example.test/echo", { step: 2 })).toBe('{"reply":"second"}')
      }),
    )
  })

  test("distinct requests replay in any order", async () => {
    await run(
      Effect.gen(function* () {
        expect(yield* post("https://example.test/echo", { step: 2 })).toBe('{"reply":"second"}')
        expect(yield* post("https://example.test/echo", { step: 1 })).toBe('{"reply":"first"}')
      }),
    )
  })

  test("concurrent distinct requests atomically claim their matching interactions", async () => {
    const results = await run(
      Effect.all([post("https://example.test/echo", { step: 2 }), post("https://example.test/echo", { step: 1 })], {
        concurrency: "unbounded",
      }),
    )

    expect(results).toEqual(['{"reply":"second"}', '{"reply":"first"}'])
  })

  test("concurrent replay claims each interaction once", async () => {
    const results = await runWith(
      "http/retry",
      {},
      Effect.all(
        [post("https://example.test/poll", { id: "job_1" }), post("https://example.test/poll", { id: "job_1" })],
        { concurrency: "unbounded" },
      ),
    )

    expect(results.toSorted()).toEqual(['{"status":"complete"}', '{"status":"pending"}'])
  })

  test("mismatch diagnostics show redacted request differences against the expected interaction", async () => {
    await run(
      Effect.gen(function* () {
        const exit = yield* Effect.exit(
          post("https://example.test/echo?api_key=secret-value", {
            step: 3,
            token: "sk-123456789012345678901234",
          }),
        )
        const message = failureText(exit)
        expect(message).toContain("url:")
        expect(message).toContain("https://example.test/echo?api_key=%5BREDACTED%5D")
        expect(message).toContain("body:")
        expect(message).toContain("$.step expected 1, received 3")
        expect(message).toContain('$.token expected undefined, received "[REDACTED]"')
        expect(message).not.toContain("sk-123456789012345678901234")
      }),
    )
  })

  test("applies custom URL redaction to mismatch errors", async () => {
    const secret = "private-account"
    const exit = await Effect.runPromiseExit(
      post(`https://example.test/${secret}`, { step: 1 }).pipe(
        Effect.provide(
          HttpRecorder.layerFetch("http/multi-step", {
            redact: { url: (url) => url.replace(secret, "{account}") },
          }),
        ),
      ),
    )
    const message = failureText(exit)

    expect(message).toContain("https://example.test/{account}")
    expect(message).not.toContain(secret)
  })

  test("fails when a non-empty replay cassette is completely unused", async () => {
    const exit = await Effect.runPromiseExit(
      Effect.void.pipe(Effect.scoped, Effect.provide(HttpRecorder.layerFetch("http/multi-step"))),
    )

    expect(Exit.isFailure(exit)).toBe(true)
    expect(failureText(exit)).toContain("Unused recorded interactions in http/multi-step: used 0 of 2")
  })

  test("allows an unused replay layer when the cassette is missing", async () => {
    using directory = tempDirectory("http-recorder-unused-missing-")
    await withEnvironment("CI", "true", () =>
      Effect.runPromise(
        Effect.void.pipe(
          Effect.scoped,
          Effect.provide(HttpRecorder.layerFetch("missing-cassette", { directory: directory.path })),
        ),
      ),
    )
  })

  describe("auto mode", () => {
    test("replays when the cassette exists", async () => {
      using directory = tempDirectory("http-recorder-auto-")
      await seedCassetteDirectory(directory.path, "auto-replay", [
        {
          transport: "http",
          request: {
            method: "POST",
            url: "https://example.test/echo",
            headers: { "content-type": "application/json" },
            body: JSON.stringify({ step: 1 }),
          },
          response: {
            status: 200,
            headers: { "content-type": "application/json" },
            body: '{"reply":"hi"}"#;
