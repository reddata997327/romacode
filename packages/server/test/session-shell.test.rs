//! Rust counterpart of the TypeScript module `romacode/packages/server/test/session-shell.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { EnvironmentHost } from "@romacode/core/environment/host"
//   import { Session } from "@romacode/schema/session"
//   import { CrossSpawnSpawner } from "@romacode/util/cross-spawn-spawner"
//   import { Effect, Schema } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerFetch } from "../src/fetch"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const SessionResponse = Schema.Struct({ data: Schema.toEncoded(Session.Info) })

const noHostOverrides = [
  CrossSpawnSpawner.node.replace(EnvironmentHost.unavailableSpawnerLayer),
  EnvironmentHost.node.replace(EnvironmentHost.unavailableLayer),
]

it.live("a shell command that cannot start answers 503, a declared status, instead of 500", () =>
  Effect.gen(function* () {
    const tmp = yield* tmpdirScoped()
    const { handler } = yield* ServerFetch.makeWithContext(
      {
        app: { version: "test" },
        database: { path: ":memory:" },
        fs: { filewatcher: false },
        models: { fetch: false },
      },
      { overrides: noHostOverrides },
    )
    const request = (path: string, body: unknown) =>
      Effect.promise(() =>
        handler(
          new Request(`http://romacode.local${path}`, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify(body),
          }),
        ),
      )
    const created = yield* request("/api/session", { location: { directory: tmp.path } })
    const id = Schema.decodeUnknownSync(SessionResponse)(yield* Effect.promise(() => created.json())).data.id

    const failed = yield* request(`/api/session/${id}/shell`, { command: "echo hi" })
    expect(failed.status).toBe(503)
    expect(yield* Effect.promise(() => failed.json())).toMatchObject({
      _tag: "ServiceUnavailableError",
      service: "shell",
    })
  }).pipe(Effect.scoped),
)

it.live("POST /api/shell and POST /api/pty answer 503 when the host has no execution plane", () =>
  Effect.gen(function* () {
    const tmp = yield* tmpdirScoped()
    const { handler } = yield* ServerFetch.makeWithContext(
      {
        app: { version: "test" },
        database: { path: ":memory:" },
        fs: { filewatcher: false },
        models: { fetch: false },
      },
      { overrides: noHostOverrides },
    )
    const post = (pathname: string, body: unknown) =>
      Effect.promise(() => {
        const url = new URL(pathname, "http://romacode.local")
        url.searchParams.set("location[directory]", tmp.path)
        return handler(
          new Request(url, {
            method: "POST",
            headers: { "content-type": "application/json" },
            body: JSON.stringify(body),
          }),
        )
      })

    const shellRes = yield* post("/api/shell", { command: "echo hi" })
    expect(shellRes.status).toBe(503)
    expect(yield* Effect.promise(() => shellRes.json())).toMatchObject({
      _tag: "ServiceUnavailableError",
      service: "shell",
    })

    const ptyRes = yield* post("/api/pty", {})
    expect(ptyRes.status).toBe(503)
    expect(yield* Effect.promise(() => ptyRes.json())).toMatchObject({
      _tag: "ServiceUnavailableError",
      service: "pty",
    })
  }).pipe(Effect.scoped),
)"#;
