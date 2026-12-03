//! Rust counterpart of the TypeScript module `romacode/packages/server/test/space.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { expect } from "bun:test"
//   import { Romacode } from "@romacode/client"
//   import { Effect } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ServerFetch } from "../src/fetch"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const authorization = `Basic ${btoa("romacode:secret")}`

const client = (handler: (request: Request) => Promise<Response>, headers?: Record<string, string>) =>
  Romacode.make({
    baseUrl: "http://romacode.local",
    headers,
    fetch: Object.assign((input: string | URL | Request, init?: RequestInit) => handler(new Request(input, init)), {
      preconnect: fetch.preconnect,
    }),
  })

// Reads the wire stream directly: each call is its own connection, with its own stream ID and HTTP status.
const subscribe = async (
  handler: (request: Request) => Promise<Response>,
  query: string,
  headers: Record<string, string> = { authorization },
) => {
  const response = await handler(new Request(`http://romacode.local/api/event?${query}`, { headers }))
  const reader = response.body?.pipeThrough(new TextDecoderStream()).getReader()
  const frames: string[] = []
  let buffer = ""
  return {
    status: response.status,
    next: async (): Promise<{ readonly type: string; readonly data: unknown }> => {
      while (frames.length === 0) {
        const chunk = await reader?.read()
        if (!chunk || chunk.done) throw new Error("event stream closed")
        const parts = (buffer + chunk.value).split("\n\n")
        buffer = parts.pop() ?? ""
        frames.push(...parts.filter((part) => part.startsWith("data: ")))
      }
      const event = JSON.parse(frames.shift()?.slice("data: ".length) ?? "")
      return { type: event.type, data: event.data }
    },
    close: () => reader?.cancel(),
  }
}

it.live("syncs a space through the API and follows it on the event stream, across a restart", () =>
  Effect.gen(function* () {
    const dir = (yield* tmpdirScoped("romacode-space-api-")).path
    const boot = ServerFetch.make({
      app: { version: "test" },
      password: "secret",
      database: { path: path.join(dir, "romacode.db") },
      config: {
        directory: dir,
        project: false,
        claude: false,
        content: "{}",
      },
      models: { fetch: false },
      fs: { filewatcher: false },
    })

    // Issued by the database, so it survives the restart below.
    let epoch = ""
    let cursor = ""
    yield* Effect.scoped(
      Effect.gen(function* () {
        const handler = yield* boot
        const writer = client(handler, { authorization })
        yield* Effect.promise(async () => {
          // A stream that subscribes to no space still connects at once and gets its other events.
          const plain = await subscribe(handler, "types=session.created")
          const connected = await plain.next()
          expect(connected.type).toBe("server.connected")
          const stream = (connected.data as { stream: string }).stream
          expect(stream).toMatch(/^[0-9a-f-]{36}$/u)
          await writer.session.create({ location: { directory: dir } })
          expect((await plain.next()).type).toBe("session.created")

          // One write and one sync cover several spaces.
          const written = await writer.experimental.space.write({
            changes: [
              { space: "app", key: "draft/1", value: '{"text":"hi","n":[1,null]}' },
              { space: "other", key: "draft/1", value: "elsewhere" },
            ],
          })
          const reader = await subscribe(handler, "types=session.created")
          const readerStream = ((await reader.next()).data as { stream: string }).stream
          expect(readerStream).not.toBe(stream)
          const synced = await writer.experimental.space.sync({ spaces: [{ space: "app" }, { space: "other" }] })
          const page = synced.pages[0]
          epoch = page?.epoch ?? ""
          expect(written).toEqual({
            spaces: [
              { space: "app", revision: 1, cursor: `${epoch}.1` },
              { space: "other", revision: 1, cursor: `${epoch}.1` },
            ],
          })
          expect(synced.pages).toEqual([
            {
              type: "snapshot",
              space: "app",
              epoch,
              revision: 1,
              entries: [{ key: "draft/1", value: '{"text":"hi","n":[1,null]}' }],
              cursor: `${epoch}.1`,
            },
            {
              type: "snapshot",
              space: "other",
              epoch,
              revision: 1,
              entries: [{ key: "draft/1", value: "elsewhere" }],
              cursor: `${epoch}.1`,
            },
          ])
          // Between the sync and the subscription.
          await writer.experimental.space.write({ changes: [{ space: "app", key: "draft/2", value: "2" }] })
          await writer.experimental.space.subscribe({
            stream: readerStream,
            spaces: [{ space: "app", cursor: page?.cursor ?? "" }],
          })
          expect(await reader.next()).toEqual({
            type: "experimental.space.updated",
            data: { space: "app", key: "draft/2", value: "2", revision: 2 },
          })
          await writer.experimental.space.write({ changes: [{ space: "other", key: "draft/1", value: "unseen" }] })
          await writer.experimental.space.write({ changes: [{ space: "app", key: "draft/1", value: null }] })
          await writer.session.create({ location: { directory: dir } })
          expect(await reader.next()).toEqual({
            type: "experimental.space.deleted",
            data: { space: "app", key: "draft/1", revision: 3 },
          })
          expect((await reader.next()).type).toBe("session.created")
          // The stream that subscribed to nothing sees no space events at all.
          expect((await plain.next()).type).toBe("session.created")
          // Unsubscribing a space the stream does not follow succeeds.
          await writer.experimental.space.unsubscribe({ stream, spaces: ["never"] })
          await reader.close()
          await plain.close()
          cursor = `${epoch}.3`

          // A closed stream, or one that never existed, cannot be subscribed.
          await expect(
            writer.experimental.s"#;
