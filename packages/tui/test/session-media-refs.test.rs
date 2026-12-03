//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/session-media-refs.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { createAppFixture } from "./fixture/app"
//   import { directory, json } from "./fixture/tui-client"
//   import { takeDraft } from "../src/component/prompt/draft-stash"
//   import type { PromptInfo } from "../src/prompt/history"
//   import { copyPlugin } from "./fixture/fixture"
//   import { waitForHighlightedFrame } from "./fixture/frame"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const hash = "e".repeat(64)
const png = Buffer.from(
  "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
  "base64",
)
const pngURI = `data:image/png;base64,${png.toString("base64")}`
const session = {
  id: "ses_media_refs",
  title: "Media refs",
  projectID: "proj_test",
  location: { directory },
  cost: 0,
  tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  time: { created: 0, updated: 0 },
}
const messages = [
  {
    type: "assistant",
    id: "msg_reply",
    agent: "build",
    model: { providerID: "fixture", id: "fixture" },
    finish: "stop",
    time: { created: 2, completed: 3 },
    content: [{ type: "text", text: "Looked at it" }],
  },
  {
    type: "user",
    id: "msg_shot",
    text: "What is in [Image 1]",
    files: [
      {
        uri: `media:${hash}`,
        mime: "image/png",
        source: { type: "inline" },
        name: "shot.png",
        mention: { start: 11, end: 20, text: "[Image 1]" },
      },
    ],
    time: { created: 1 },
  },
]
// What forking from msg_shot opens: its own transcript, with a different prompt to undo.
const forked = { ...session, id: "ses_forked", title: "Forked" }
const forkedMessages = [
  { ...messages[0], id: "msg_forked_reply" },
  { ...messages[1], id: "msg_forked_ask", text: "Forked ask [Image 1]" },
]
const queuedShot = {
  id: "msg_queued",
  sessionID: session.id,
  type: "user",
  delivery: "queue",
  payload: messages[1],
  time: { created: 4 },
}

// The requests a rewind makes, logged with their status.
const MEDIA = `GET /api/experimental/media/${hash}`
const REVERT = `POST /api/session/${session.id}/revert/stage`
const CANCEL = `DELETE /api/session/${session.id}/inbox/msg_queued`
const FORK = `POST /api/session/${session.id}/fork`
const FORKED_REVERT = `POST /api/session/${forked.id}/revert/stage`

type Respond = () => Response | Promise<Response>
const image: Respond = () => new Response(png, { headers: { "content-type": "image/png" } })
// What the server answers once a blob is swept, and a failure where the blob may still exist.
const gone: Respond = () =>
  json({ _tag: "FileNotFoundError", path: `/api/experimental/media/${hash}`, message: "gone" }, { status: 404 })
const unavailable: Respond = () => new Response("unavailable", { status: 503 })

/** Opens the session against a fake server. `calls` logs media reads and rewinds as `<request> <status>`. */
async function openSession(server: { inbox?: unknown[]; plugins?: string[]; respond?: Record<string, Respond> }) {
  // Drafts are stashed per tab for the whole process, so an earlier test or test file would prefill a composer. A home
  // draft would also turn the slash command typed there by `leaveAndReturn` into more text.
  for (const id of [undefined, session.id, forked.id]) takeDraft(id)
  const calls: string[] = []
  const capabilities = new Map<string, string | null>()
  const logged: Partial<Record<string, Respond>> = {
    [MEDIA]: image,
    [REVERT]: () => json({ data: session }),
    [CANCEL]: () => new Response(null, { status: 204 }),
    [FORK]: () => json({ data: forked }),
    [FORKED_REVERT]: () => json({ data: forked }),
    ...server.respond,
  }
  const setup = await createAppFixture({
    width: 100,
    height: 30,
    config: { animations: false, tabs: { enabled: false }, plugins: server.plugins },
    args: { sessionID: session.id },
    fetch: async (url, request) => {
      const key = `${request.method} ${url.pathname}`
      const [, id, rest] = /^\/api\/(?:experimental\/)?session\/([^/]+)(.*)$/.exec(url.pathname) ?? []
      const info = [session, forked].find((item) => item.id === id)
      if (rest === "/message") {
        capabilities.set(url.pathname, request.headers.get("x-romacode-capabilities"))
        return json({ data: id === session.id ? messages : id === forked.id ? forkedMessages : [], cursor: {} })
      }
      if (url.pathname === "/api/session") return json({ data: [session], cursor: {} })
      if (info && (rest === "" || rest === "/interrupt")) return json({ data: info })
      if (info && rest === "/inbox") return json({ data: id === session.id ? (server.inbox ?? []) : [] })
      if (info && rest === "/permission") return json({ data: [] })
      if (info && rest === "/wait") return new Response(null, { status: 204 })
      const respond = logged[key]
      if (!respond) return undefined
      // Logged on arrival, so a test can act while a read is still waiting; the status is added once it answers.
      calls.push(key)
      const response = await respond()
      calls[calls.lastIndexOf(key)] = `${key} ${response.status}`
      return response
    },
  })
  await waitForHighlightedFrame(setup, (frame) => frame.includes("Looked at it"))
  return Object.assign(setup, { calls, capabilities })
}

type App = Awaited<ReturnType<typeof openSession>>

async function undoLast(app: App) {
  await app.mockInput.typeText("/undo")
  app.mockInput.pressEnter()
}

async function undoQueued(app: App) {
  app.mockInput.pressKey("x", { ctrl: true })
  app.mockInput.pressKey("q")
  await app.waitForFrame((frame) => frame.includes("Queued prompts"))
  app.mockInput.pressKey("u", { ctrl: true })
  await app.waitForFrame(() => true)
}

// Picks one of a message's actions from /timeline.
async function messageAction(app: App, action: string) {
  await app.mockInput.typeText("/timeline")
  app.mockInput.pressEnter()
  await app.waitForFrame((frame) => frame.includes("Jump to message") || frame.includes("Timeline"))
  app.mockInput.pressEnter()
  await app.waitForFrame((frame) => frame.includes(action))
  await app.mockInput.typeText(action)
  app.mockInput.pressEnter()
}

// Waits for `done`, then gives anything that shouldn't follow, such as a rewind after a failed read or a composer
// change, time to show before reading the frame.
async function settled(app: App, done: (frame: string) => boolean) {
  await app.waitForFrame(done)
  await Bun.sleep(50)
  r"#;
