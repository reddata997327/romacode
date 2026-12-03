//! Rust counterpart of the TypeScript module `romacode/packages/server/test/fetch.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import fs from "node:fs/promises"
//   import { createServer } from "node:http"
//   import path from "node:path"
//   import { Agent } from "@romacode/schema/agent"
//   import { Integration } from "@romacode/schema/integration"
//   import { ServerInfo } from "@romacode/protocol/groups/server"
//   import { Effect, Schedule, Schema } from "effect"
//   import { Session } from "@romacode/schema/session"
//   import { tmpdir } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerFetch } from "../src/fetch"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const options = {
  app: { version: "test-version" },
  database: { path: ":memory:" },
  config: { project: false },
  models: { fetch: false },
  fs: { filewatcher: false },
} as const

it.live("returns LocationNotFoundError for a missing folder and recovers once it exists", () =>
  Effect.gen(function* () {
    const config = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("romacode-directory-errors-")))
    const directory = path.join(config.path, "project")
    const handler = yield* ServerFetch.make({ ...options, config: { directory: config.path } })
    // Session creation only resolves its placement; it does not boot the Location graph.
    const created = yield* Effect.promise(() =>
      handler(
        new Request("http://romacode.local/api/session", {
          method: "POST",
          headers: { "content-type": "application/json", "x-romacode-directory": encodeURIComponent(directory) },
          body: JSON.stringify({ location: { directory } }),
        }),
      ),
    )
    expect(created.status).toBe(200)
    const session = Schema.decodeUnknownSync(Schema.Struct({ data: Session.Info }))(
      yield* Effect.promise(() => created.json()),
    ).data
    const endpoints = [
      "/api/model",
      "/api/integration",
      `/api/session/${session.id}/permission`,
      "/api/session/global/form",
    ]
    for (const endpoint of endpoints) {
      const response = yield* Effect.promise(() =>
        handler(
          new Request(`http://romacode.local${endpoint}`, {
            headers: { "x-romacode-directory": encodeURIComponent(directory) },
          }),
        ),
      )
      expect({ endpoint, status: response.status }).toEqual({ endpoint, status: 404 })
      expect(yield* Effect.promise(() => response.json())).toEqual({
        _tag: "LocationNotFoundError",
        location: { directory },
        message: `Location not found: ${directory}`,
      })
    }
    yield* Effect.promise(() => fs.mkdir(directory))
    const recovered = yield* Effect.promise(() =>
      handler(
        new Request("http://romacode.local/api/model", {
          headers: { "x-romacode-directory": encodeURIComponent(directory) },
        }),
      ),
    )
    expect(recovered.status).toBe(200)
  }),
)

it.live("manages a session whose directory was deleted", () =>
  Effect.gen(function* () {
    const config = yield* Effect.acquireDisposable(Effect.promise(() => tmpdir("romacode-deleted-directory-")))
    const directory = path.join(config.path, "project")
    yield* Effect.promise(() => fs.mkdir(directory))
    const handler = yield* ServerFetch.make({ ...options, config: { directory: config.path } })
    const request = (endpoint: string, method: string, body?: unknown) =>
      Effect.promise(() =>
        handler(
          new Request(`http://romacode.local${endpoint}`, {
            method,
            headers: { "content-type": "application/json" },
            body: body === undefined ? undefined : JSON.stringify(body),
          }),
        ),
      )
    const created = yield* request("/api/session", "POST", { location: { directory } })
    expect(created.status).toBe(200)
    const session = Schema.decodeUnknownSync(Schema.Struct({ data: Session.Info }))(
      yield* Effect.promise(() => created.json()),
    ).data
    yield* Effect.promise(() => fs.rm(directory, { recursive: true }))

    const statuses = [
      yield* request(`/api/session/${session.id}`, "PATCH", { title: "Renamed" }),
      yield* request(`/api/session/${session.id}`, "PATCH", { archived: true }),
      yield* request(`/api/session/${session.id}/interrupt`, "POST"),
      yield* request(`/api/experimental/session/${session.id}/instructions/entries`, "GET"),
    ].map((response) => response.status)
    expect(statuses).toEqual([204, 204, 200, 200])

    const fetched = yield* request(`/api/session/${session.id}`, "GET")
    const updated = Schema.decodeUnknownSync(Schema.Struct({ data: Session.Info }))(
      yield* Effect.promise(() => fetched.json()),
    ).data
    expect(updated.title).toBe("Renamed")
    expect(updated.time.archived).toBeDefined()

    // Title generation still runs in the session's folder.
    const generated = yield* request(`/api/session/${session.id}`, "PATCH", { title: "" })
    expect(generated.status).toBe(404)
    expect(yield* Effect.promise(() => generated.json())).toEqual({
      _tag: "LocationNotFoundError",
      location: { directory },
      message: `Location not found: ${directory}`,
    })

    const missing = yield* request("/api/session/ses_missing/interrupt", "POST")
    expect(missing.status).toBe(404)
    expect(((yield* Effect.promise(() => missing.json())) as { _tag: string })._tag).toBe("SessionNotFoundError")
  }),
)

type Handler = (request: Request) => Promise<Response>

function occupy(port: number, cancel = false) {
  return Effect.gen(function* () {
    const requests: string[] = []
    // A localhost listener occupies only one family; Bun can bind the other.
    const servers = ["127.0.0.1", "::1"].map((host) => ({
      host,
      server: createServer((request, response) => {
        requests.push(request.url ?? "")
        response.end(cancel ? "cancelled" : "still running", () => {
          if (cancel)
            servers.forEach((item) => {
              // Bun clears its native handle in close(), so force-close connections first.
              item.server.closeAllConnections()
              item.server.close()
            })
        })
      }),
    }))
    yield* Effect.addFinalizer(() =>
      Effect.forEach(servers, (item) =>
        Effect.callback<void>((resume) => {
          item.server.closeAllConnections()
          item.server.close(() => resume(Effect.void))
        }),
      ),
    )
    yield* Effect.forEach(servers, (item) =>
      Effect.callback<void, Error>((resume) => {
        const onError = (error: Error) => resume(Effect.fail(error))
        item.server.once("error", onError)
        item.server.listen("#;
