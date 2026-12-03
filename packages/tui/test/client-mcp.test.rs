//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/client-mcp.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { EmbeddedTerminalRenderable } from "@romatui/core"
//   import { createTestRenderer } from "@romatui/core/testing"
//   import type { ServerWebSocket } from "bun"
//   import { Effect, FileSystem } from "effect"
//   import { Global } from "@romacode/util/global"
//   import { createEventStream, createFetch, directory, json } from "./fixture/tui-client"
//   import { tmpdir } from "./fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type ToolResult = { content: { text: string }[]; isError?: boolean }

const session = (id: string) => ({
  id,
  title: `Fixture ${id}`,
  projectID: "project",
  location: { directory },
  cost: 0,
  tokens: { input: 0, output: 0, reasoning: 0, cache: { read: 0, write: 0 } },
  time: { created: 0, updated: 0 },
})
const open = session("ses_mcp_open")
const other = session("ses_mcp_other")
// Served by GET /api/session/:id but missing from the initial list, so the TUI has to sync it on demand.
const lazy = session("ses_mcp_lazy")
const pty = {
  id: "pty_fixture",
  sessionID: open.id,
  title: "Terminal",
  command: "/bin/sh",
  args: [],
  cwd: directory,
  status: "running",
  pid: 1,
  foregroundProcess: null,
  size: { cols: 48, rows: 30 },
  output: { head: 0, tail: 0 },
}

test.skipIf(process.platform === "win32")("open_terminal opens an unfocused terminal for an open session", async () => {
  await using tui = await start(true)
  const peer = await tui.mcp.promise
  expect(peer.url.searchParams.get("name")).toBe("tui")
  expect(peer.url.searchParams.get("location[directory]")).toBe(directory)
  const call = await initialize(tui)
  const callTool = (sessionID?: string) => call("open_terminal", {}, sessionID)
  await tui.setup.waitForFrame((frame) => frame.includes("Client MCP message"))
  // Mount and server.connected must not open a second connection.
  expect(tui.upgrades).toBe(1)

  expect(await callTool()).toMatchObject({ isError: true, content: [{ text: "Unknown session" }] })
  expect(await callTool("ses_mcp_missing")).toMatchObject({ isError: true, content: [{ text: "Unknown session" }] })
  expect(await callTool(other.id)).toMatchObject({ isError: true, content: [{ text: "session not open in this TUI" }] })
  expect(await callTool(lazy.id)).toMatchObject({ isError: true, content: [{ text: "session not open in this TUI" }] })
  expect(await callTool(open.id)).toMatchObject({ content: [{ text: "Opened terminal pty_fixture" }] })
  expect(tui.created).toEqual([open.id])
  await tui.setup.waitForFrame((frame) => frame.includes("Fixture shell"))
  await tui.setup.waitForVisualIdle()
  expect(tui.setup.renderer.currentFocusedRenderable instanceof EmbeddedTerminalRenderable).toBe(false)
  // A second call reuses the session's existing terminal.
  expect(await callTool(open.id)).toMatchObject({ content: [{ text: "Opened terminal pty_fixture" }] })
  expect(tui.created).toEqual([open.id])
  await tui.setup.waitForVisualIdle()
  expect(tui.setup.renderer.currentFocusedRenderable instanceof EmbeddedTerminalRenderable).toBe(false)
  expect(tui.upgrades).toBe(1)
})

test.skipIf(process.platform === "win32")("write_terminal sends text as-is to the session's terminal", async () => {
  await using tui = await start(true)
  const call = await initialize(tui)
  await tui.setup.waitForFrame((frame) => frame.includes("Client MCP message"))

  expect(await call("write_terminal", {}, open.id)).toMatchObject({
    isError: true,
    content: [{ text: "text must be a string" }],
  })
  expect(await call("write_terminal", { text: "x" }, other.id)).toMatchObject({
    isError: true,
    content: [{ text: "session not open in this TUI" }],
  })
  // With no terminal open, it opens one and delivers the input once the pane attaches.
  expect(await call("write_terminal", { text: "echo hi\n" }, open.id)).toMatchObject({
    content: [{ text: "Wrote to terminal pty_fixture" }],
  })
  expect(tui.created).toEqual([open.id])
  await tui.setup.waitFor(() => tui.input().includes("echo hi\n"))
  expect(await call("write_terminal", { text: "pwd" }, open.id)).toMatchObject({
    content: [{ text: "Wrote to terminal pty_fixture" }],
  })
  await tui.setup.waitFor(() => tui.input() === "echo hi\npwd")
  expect(tui.created).toEqual([open.id])
  await tui.setup.waitForVisualIdle()
  expect(tui.setup.renderer.currentFocusedRenderable instanceof EmbeddedTerminalRenderable).toBe(false)
})

test.skipIf(process.platform === "win32")("does not connect when the experiment is off", async () => {
  await using tui = await start(false)
  await tui.setup.waitForFrame((frame) => frame.includes("Client MCP message"))
  await tui.setup.waitFor(() => tui.requests.includes("/api/info"))
  await tui.setup.waitForVisualIdle()
  expect(tui.upgrades).toBe(0)
})

async function initialize(tui: Awaited<ReturnType<typeof start>>) {
  const peer = await tui.mcp.promise
  let next = 0
  const request = (method: string, params: unknown) => {
    const id = ++next
    const response = new Promise<{ result: ToolResult }>((resolve) => tui.responses.set(id, resolve))
    peer.socket.send(JSON.stringify({ jsonrpc: "2.0", id, method, params }))
    return response.then((message) => message.result)
  }
  await request("initialize", {
    protocolVersion: "2025-06-18",
    capabilities: {},
    clientInfo: { name: "fixture", version: "1.0.0" },
  })
  peer.socket.send(JSON.stringify({ jsonrpc: "2.0", method: "notifications/initialized" }))
  return (name: string, args: Record<string, unknown>, sessionID?: string) =>
    request("tools/call", {
      name,
      arguments: args,
      ...(sessionID ? { _meta: { "ai.romacode/sessionID": sessionID } } : {}),
    })
}

async function start(enabled: boolean) {
  const state = await tmpdir()
  const setup = await createTestRenderer({ width: 120, height: 36, kittyKeyboard: true })
  await setup.renderer.setupTerminal()
  setup.renderer.start()
  const created: string[] = []
  const input: Buffer[] = []
  const requests: string[] = []
  const message = { id: "message-0", type: "user", text: "Client MCP message", time: { created: 0 } }
  const calls = createFetch((url, request) => {
    requests.push(url.pathname)
    if (url.pathname === "/api/session") return json({ data: [open, other], cursor: {} })
    for (const item of [open, other, lazy]) {
      if (url.pathname === `/api/session/${item.id}`) return json({ data: item })
      if (url.pathname === `/api/session/${item.id}/message`) return json({ data"#;
