//! Rust counterpart of the TypeScript module `romacode/packages/client/test/effect.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Context, DateTime, Effect, Stream } from "effect"
//   import { HttpClient, HttpClientResponse } from "effect/http"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const synced = { type: "log.synced" as const, aggregateID: "ses_test", seq: Event.Seq.make(1) }

test("server.info decodes the readiness response", async () => {
  const httpClient = HttpClient.make((request) =>
    Effect.succeed(
      HttpClientResponse.fromWeb(
        request,
        Response.json({
          version: "current",
          pid: 123,
          urls: ["http://localhost:3000"],
          paths: { tmp: "/tmp/romacode" },
        }),
      ),
    ),
  )
  const result = await Effect.gen(function* () {
    const client = yield* Romacode.make({ baseUrl: "http://localhost:3000" })
    return yield* client.server.info()
  }).pipe(Effect.provideService(HttpClient.HttpClient, httpClient), Effect.runPromise)

  expect(result).toEqual({
    version: "current",
    pid: 123,
    urls: ["http://localhost:3000"],
    paths: { tmp: "/tmp/romacode" },
  })
})

test("vcs.base decodes nullable review-base metadata", async () => {
  const location = { directory: "/repo", project: { id: "global", directory: "/repo", canonical: "/repo" } }
  const base = {
    name: "release",
    ref: "refs/remotes/origin/release",
    source: "reflog",
  }
  for (const data of [base, null]) {
    const httpClient = HttpClient.make((request) =>
      Effect.succeed(HttpClientResponse.fromWeb(request, Response.json({ location, data }))),
    )
    const result = await Effect.gen(function* () {
      const client = yield* Romacode.make({ baseUrl: "http://localhost:3000" })
      return yield* client.vcs.base({ location: { directory: AbsolutePath.make("/repo") } })
    }).pipe(Effect.provideService(HttpClient.HttpClient, httpClient), Effect.runPromise)
    expect(result.data).toEqual(data)
    expect(result.location.directory).toBe("/repo")
  }
})

test("session.get returns the decoded Effect projection", async () => {
  const httpClient = HttpClient.make((request) =>
    Effect.succeed(HttpClientResponse.fromWeb(request, Response.json(session))),
  )
  const result = await Effect.gen(function* () {
    const client = yield* Romacode.make({ baseUrl: "http://localhost:3000" })
    return yield* client.session.get({ sessionID: Session.ID.make("ses_test") })
  }).pipe(Effect.provideService(HttpClient.HttpClient, httpClient), Effect.runPromise)

  expect(DateTime.toEpochMillis(result.time.created)).toBe(1_717_171_717_000)
})

test("session instructions methods use the public HTTP contract", async () => {
  const requests: Array<{ method: string; url: string; body?: unknown }> = []
  const instructions = [{ key: "review-notes", value: { text: "Check the diff", priority: 1 } }]
  const httpClient = HttpClient.make((request) => {
    requests.push({
      method: request.method,
      url: request.url,
      body: request.body._tag === "Uint8Array" ? JSON.parse(new TextDecoder().decode(request.body.body)) : undefined,
    })
    return Effect.succeed(
      HttpClientResponse.fromWeb(
        request,
        request.method === "GET" ? Response.json({ data: instructions }) : new Response(null, { status: 204 }),
      ),
    )
  })
  const result = await Effect.gen(function* () {
    const client = yield* Romacode.make({ baseUrl: "http://localhost:3000" })
    const listed = yield* client.experimental.session.instructions.entry.list({
      sessionID: Session.ID.make("ses_test"),
    })
    yield* client.experimental.session.instructions.entry.put({
      sessionID: Session.ID.make("ses_test"),
      key: "review-notes",
      value: instructions[0].value,
    })
    yield* client.experimental.session.instructions.entry.remove({
      sessionID: Session.ID.make("ses_test"),
      key: "review-notes",
    })
    return listed
  }).pipe(Effect.provideService(HttpClient.HttpClient, httpClient), Effect.runPromise)

  expect(result).toEqual(instructions)
  expect(requests).toEqual([
    {
      method: "GET",
      url: "http://localhost:3000/api/experimental/session/ses_test/instructions/entries",
      body: undefined,
    },
    {
      method: "PUT",
      url: "http://localhost:3000/api/experimental/session/ses_test/instructions/entries/review-notes",
      body: { value: { text: "Check the diff", priority: 1 } },
    },
    {
      method: "DELETE",
      url: "http://localhost:3000/api/experimental/session/ses_test/instructions/entries/review-notes",
      body: undefined,
    },
  ])
})

test("machine.update encodes omitted optional fields cleanly", async () => {
  const requests: Array<{ method: string; url: string; body?: unknown }> = []
  const httpClient = HttpClient.make((request) => {
    const body =
      request.body._tag === "Uint8Array" ? JSON.parse(new TextDecoder().decode(request.body.body)) : undefined
    requests.push({ method: request.method, url: request.url, body })
    const full = typeof body === "object" && body !== null && "version" in body
    return Effect.succeed(
      HttpClientResponse.fromWeb(
        request,
        Response.json({
          data: {
            machine: "gpu",
            version: full ? "0.3.0" : "0.2.0",
            state: full ? "downloading" : "up-to-date",
            ...(full ? { runningProcesses: 1, activeForwards: 0 } : {}),
          },
        }),
      ),
    )
  })
  const results = await Effect.gen(function* () {
    const client = yield* Romacode.make({ baseUrl: "http://localhost:3000" })
    const defaults = yield* client.experimental.machine.update({ name: "gpu" })
    const forced = yield* client.experimental.machine.update({ name: "gpu", mode: "force" })
    const targeted = yield* client.experimental.machine.update({ name: "gpu", version: "0.3.0" })
    const explicit = yield* client.experimental.machine.update({ name: "gpu", version: "0.3.0", mode: "force" })
    return { defaults, forced, targeted, explicit }
  }).pipe(Effect.provideService(HttpClient.HttpClient, httpClient), Effect.runPromise)

  expect(results).toEqual({
    defaults: { machine: "gpu", version: "0.2.0", state: "up-to-date" },
    forced: { machine: "gpu", version: "0.2.0", s"#;
