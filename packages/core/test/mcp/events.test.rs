//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/events.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, spyOn } from "bun:test"
//   import { InMemoryTransport, type JSONRPCMessage } from "@modelcontextprotocol/client"
//   import { McpClient } from "@romacode/core/mcp/client"
//   import { Cause, Clock, Effect, Exit, Fiber, Layer, Queue, Stream } from "effect"
//   import { TestClock } from "effect/testing"
//   import { hostEnvironmentLayer } from "../fixture/environment"
//   import { testEffect } from "../lib/effect"
//   import { serve } from "./fixture/http"
//   import { remote, until, world } from "./harness"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(hostEnvironmentLayer)

/** A 2026-07-28 MCP server speaking raw JSON-RPC that offers two pages of event types and records the streams opened on it. */
const eventServer = Effect.fnUntraced(function* (
  input: { offers?: boolean; declares?: boolean; protocol?: "legacy" } = {},
) {
  const [client, server] = InMemoryTransport.createLinkedPair()
  type Request = { readonly id: string | number; readonly params: unknown }
  const state: {
    capabilities: unknown
    lists: unknown[]
    streams: Request[]
    listens: Request[]
    cancelled: unknown[]
  } = { capabilities: undefined, lists: [], streams: [], listens: [], cancelled: [] }
  const reply = (id: string | number, result: Record<string, unknown>) =>
    server.send({ jsonrpc: "2.0", id, result: { resultType: "complete", ...result } })
  const capabilities =
    input.offers === false ? {} : { extensions: { "io.modelcontextprotocol/events": { listChanged: true } } }
  server.onmessage = (message: JSONRPCMessage) => {
    if (!("method" in message)) return
    // Every 2026-07-28 request carries the protocol envelope in `_meta`; the tests check the rest.
    const { _meta: meta, ...params } = message.params ?? {}
    if (message.method === "notifications/cancelled") state.cancelled.push(params.requestId)
    if (!("id" in message)) return
    if (message.method === "server/discover") {
      state.capabilities = meta?.["io.modelcontextprotocol/clientCapabilities"]
      void reply(message.id, {
        _meta: { "io.modelcontextprotocol/serverInfo": { name: "jobs", version: "1.0.0" } },
        supportedVersions: ["2026-07-28"],
        capabilities,
      })
    }
    if (message.method === "initialize") {
      state.capabilities = params.capabilities
      void reply(message.id, {
        protocolVersion: params.protocolVersion,
        capabilities,
        serverInfo: { name: "jobs", version: "1.0.0" },
      })
    }
    if (message.method === "events/list") {
      state.lists.push(params)
      void reply(
        message.id,
        params.cursor === "page-2"
          ? {
              events: [
                { name: "job.failed", delivery: ["push", "future"], inputSchema: {}, payloadSchema: {} },
                // Malformed: no payloadSchema. Skipped without hiding the others.
                { name: "job.broken", delivery: ["push"], inputSchema: {} },
              ],
            }
          : {
              events: [
                {
                  name: "job.finished",
                  description: "A job ended",
                  delivery: ["push", "poll"],
                  inputSchema: { type: "object" },
                  payloadSchema: { type: "object" },
                },
              ],
              nextCursor: "page-2",
            },
      )
    }
    if (message.method === "events/stream") state.streams.push({ id: message.id, params })
    if (message.method === "subscriptions/listen") {
      state.listens.push({ id: message.id, params })
      void server.send({
        jsonrpc: "2.0",
        method: "notifications/subscriptions/acknowledged",
        params: {
          notifications: params.notifications,
          _meta: { "io.modelcontextprotocol/subscriptionId": message.id },
        },
      })
    }
  }
  yield* Effect.promise(() => server.start())
  const notify = (type: string, id: string | number, params: Record<string, unknown> = {}) =>
    Effect.promise(() =>
      server.send({
        jsonrpc: "2.0",
        method: `notifications/events/${type}`,
        params: { ...params, _meta: { "io.modelcontextprotocol/subscriptionId": id } },
      }),
    )
  const connection = yield* McpClient.connect({
    server: "jobs",
    target: { type: "attached", transport: client, protocol: input.protocol ?? "2026-07-28" },
    directory: import.meta.dir,
    events: input.declares ?? true,
  })
  return {
    state,
    events: connection.events,
    notify,
    event: (id: string | number, eventId: string, cursor?: string) =>
      notify("event", id, {
        eventId,
        name: "job.finished",
        timestamp: "2026-11-10T00:00:00Z",
        data: { eventId },
        cursor,
      }),
    close: (id: string | number) => Effect.promise(() => reply(id, {})),
  }
})

const reached = (check: () => boolean) =>
  Effect.promise(async () => {
    const deadline = Date.now() + 5_000
    while (!check()) {
      if (Date.now() > deadline) throw new Error("timed out")
      await Bun.sleep(1)
    }
  })

const required = <A>(value: A | undefined) => {
  if (value === undefined) throw new Error("expected a value")
  return value
}

describe("MCP events client", () => {
  it.effect("declares the extension and lists every page of event types", () =>
    Effect.gen(function* () {
      const server = yield* eventServer()
      expect(server.state.capabilities).toMatchObject({ extensions: { "io.modelcontextprotocol/events": {} } })
      expect(yield* required(server.events).list()).toEqual([
        {
          name: "job.finished",
          description: "A job ended",
          delivery: ["push", "poll"],
          inputSchema: { type: "object" },
          payloadSchema: { type: "object" },
        },
        { name: "job.failed", delivery: ["push", "future"], inputSchema: {}, payloadSchema: {} },
      ])
      expect(server.state.lists.slice(0, 2)).toEqual([{}, { cursor: "page-2" }])
      // It listens for event list changes and relists once the listen opens, again on a change, and again after a
      // listen the server ended is reopened. Each relist reads both pages.
      yield* reached(() => server.state.listens.length === 1 && server.state.lists.length === 4)
      expect(server.state.listens[0].params).toEqual({ notifications: { eventsListChanged: true } })
      yield* server.notify("list_changed", server.state.listens[0].id)
      yield* reached(() => server.state.lists.length === 6)
      yield* server.close(server.state.listens[0].id)
      // The listen reop"#;
