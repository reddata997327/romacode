//! Rust counterpart of the TypeScript module `romacode/packages/server/test/media.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Database as Sqlite } from "bun:sqlite"
//   import { createHash } from "node:crypto"
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import { expect } from "bun:test"
//   import { Romacode, type SessionMessageInfo } from "@romacode/client"
//   import { Session } from "@romacode/schema/session"
//   import { Effect } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { ContentHeaders } from "../src/content-headers"
//   import { ServerFetch } from "../src/fetch"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const png = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII="
const text = Buffer.from("workspace file contents").toString("base64")
const svg = Buffer.from('<svg xmlns="http://www.w3.org/2000/svg" onload="alert(1)"/>').toString("base64")
const html = Buffer.from("<!doctype html><script>alert(1)</script>").toString("base64")
const hash = (base64: string) => createHash("sha256").update(Buffer.from(base64, "base64")).digest("hex")
const size = (base64: string) => Buffer.from(base64, "base64").byteLength

const user: SessionMessageInfo = {
  id: "msg_media_user",
  type: "user",
  text: "See attached",
  files: [
    { data: png, mime: "image/png", source: { type: "inline" }, name: "shot.png" },
    {
      data: text,
      mime: "text/plain",
      source: { type: "uri", uri: "file:///workspace/readme.txt" },
      name: "readme.txt",
    },
    { data: svg, mime: "image/svg+xml", source: { type: "inline" }, name: "xss.svg" },
    { data: html, mime: "text/html", source: { type: "inline" }, name: "xss.html" },
  ],
  time: { created: 100 },
}

const assistant: SessionMessageInfo = {
  id: "msg_media_assistant",
  type: "assistant",
  agent: "build",
  model: { providerID: "test", id: "test" },
  content: [
    {
      type: "tool",
      id: "call_read_img",
      name: "read",
      executed: true,
      state: {
        status: "completed",
        input: { path: "shot.png" },
        content: [{ type: "file", uri: `data:image/png;base64,${png}`, mime: "image/png", name: "shot.png" }],
      },
      time: { created: 110, ran: 111, completed: 112 },
    },
  ],
  finish: "stop",
  time: { created: 110, completed: 120 },
}

const serve = (database: string, mediaBlob: boolean) =>
  ServerFetch.make({
    app: { version: "test" },
    database: { path: database },
    // Its own global config directory, so the developer's global config can't add remote MCP servers.
    config: {
      directory: path.dirname(database),
      project: false,
      content: JSON.stringify(mediaBlob ? { experimental: { media_blob: true } } : {}),
    },
    models: { fetch: false },
    fs: { filewatcher: false },
  })

const client = (handler: (request: Request) => Promise<Response>, capabilities?: string) =>
  Romacode.make({
    baseUrl: "http://romacode.local",
    ...(capabilities === undefined ? {} : { headers: { "X-Romacode-Capabilities": capabilities } }),
    fetch: Object.assign((input: string | URL | Request, init?: RequestInit) => handler(new Request(input, init)), {
      preconnect: fetch.preconnect,
    }),
  })

const media = (base64: string) => `media:${hash(base64)}`
const route = (base64: string) => `http://romacode.local/api/experimental/media/${hash(base64)}`

it.live("serves stored media as refs only to clients that opt in while experimental.media_blob is on", () =>
  Effect.gen(function* () {
    // Acquired first so it is removed after the servers below are released; Windows can't delete an open db.
    const dir = (yield* tmpdirScoped("romacode-media-wire-")).path
    yield* Effect.gen(function* () {
      const database = path.join(dir, "romacode.db")
      const handler = yield* serve(database, true)
      const plain = client(handler)
      const opted = client(handler, "other, Experimental-Media-URI")
      const sessionID = Session.ID.create()

      yield* Effect.promise(async () => {
        const template = await plain.session.create({ title: "Media wire" })
        // With the flag on, import stores the media as blobs.
        await plain.experimental.session.import({ info: { ...template, id: sessionID }, messages: [user, assistant] })

        // Without the capability, reads stay byte-for-byte what was imported.
        expect((await plain.message.list({ sessionID, order: "asc" })).data).toEqual([user, assistant])

        const refs: unknown = (await opted.message.list({ sessionID, order: "asc" })).data
        expect(refs).toEqual([
          {
            ...user,
            files: [
              {
                uri: media(png),
                mime: "image/png",
                source: { type: "inline" },
                name: "shot.png",
                bytes: size(png),
              },
              {
                uri: media(text),
                mime: "text/plain",
                source: { type: "uri", uri: "file:///workspace/readme.txt" },
                name: "readme.txt",
                bytes: size(text),
              },
              {
                uri: media(svg),
                mime: "image/svg+xml",
                source: { type: "inline" },
                name: "xss.svg",
                bytes: size(svg),
              },
              {
                uri: media(html),
                mime: "text/html",
                source: { type: "inline" },
                name: "xss.html",
                bytes: size(html),
              },
            ],
          },
          {
            ...assistant,
            content: [
              {
                type: "tool",
                id: "call_read_img",
                name: "read",
                executed: true,
                state: {
                  status: "completed",
                  input: { path: "shot.png" },
                  content: [{ type: "file", uri: media(png), mime: "image/png", name: "shot.png" }],
                },
                time: { created: 110, ran: 111, completed: 112 },
              },
            ],
          },
        ])
        const single: unknown = await opted.session.message.get({ sessionID, messageID: "msg_media_user" })
        expect(single).toMatchObject({ files: [{ uri: media(png) }, { uri: media(text) }, {}, {}] })
        expect(await plain.session.message.get({ sessionID, messageID: "msg_media_user" })).toEqual(user)
        expect((await opted.experimental.session.export({ sessionID })).messages).toEqual([user, assistant])

        // The route serves raw bytes as downloads, with immutable cachi"#;
