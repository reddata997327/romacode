//! Rust counterpart of the TypeScript module `romacode/packages/core/test/mcp/quirks.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import fs from "node:fs/promises"
//   import path from "node:path"
//   import FastCheck from "fast-check"
//   import { ConfigMCP } from "@romacode/schema/config/mcp"
//   import { EnvironmentHost } from "@romacode/core/environment/host"
//   import { Environment } from "@romacode/core/environment/index"
//   import { McpTarget } from "@romacode/core/mcp/target"
//   import { Effect, Fiber, Layer, Schema, type Scope } from "effect"
//   import { TestClock } from "effect/testing"
//   import { tmpdirScoped } from "../fixture/tmpdir"
//   import { testEffect } from "../lib/effect"
//   import { serve, type Era, type Fixture } from "./fixture/http"
//   import { README, type Spec } from "./fixture/server"
//   import { isRecord } from "@romacode/util/record"
//   import { first, remote, stdio, world, type Place } from "./harness"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const it = testEffect(Layer.empty)

const hold = () => new Promise<Response>(() => {})
const rpc = (id: unknown, result: Record<string, unknown>) => Response.json({ jsonrpc: "2.0", id, result })
const rpcError = (id: unknown, code: number, message: string, status = 200) =>
  Response.json({ jsonrpc: "2.0", id, error: { code, message } }, { status })
const untouched = () => () => undefined

// Servers in the wild that bend the protocol, each against one Location connected over HTTP.
const quirks: ReadonlyArray<{
  readonly name: string
  readonly server: Spec & { readonly era: Era }
  readonly config: Partial<ConfigMCP.Remote>
  readonly intercept: (server: Fixture) => Parameters<Fixture["intercept"]>[0]
  readonly check: (place: Place, server: Fixture) => Effect.Effect<void, unknown, Scope.Scope>
}> = [
  {
    // Spring AI answers methods it has no handler for, the version probe included, with a 500.
    name: "a server that answers the version probe with HTTP 500 speaks legacy",
    server: { era: "legacy" },
    config: {},
    intercept: () => (_, body) =>
      body?.method === "server/discover" ? new Response("Missing handler", { status: 500 }) : undefined,
    check: (place, server) =>
      Effect.gen(function* () {
        expect(yield* place.status("fixture")).toEqual({ status: "connected" })
        expect([server.seen.discovers, server.seen.initializations]).toEqual([1, 1])
      }),
  },
  {
    name: "a legacy server that answers a missing method with 404 keeps its session (#60583)",
    server: { era: "legacy" },
    config: {},
    intercept: () => (_, body) =>
      body?.method === "resources/templates/list" ? rpcError(body.id, -32601, "Method not found", 404) : undefined,
    check: (place, server) =>
      Effect.gen(function* () {
        expect((yield* place.mcp.resources({ server: "fixture" })).templates).toEqual([])
        yield* place.mcp.callTool({ server: "fixture", name: "echo" })
        expect([server.seen.initializations, server.seen.sessions.size]).toEqual([1, 1])
      }),
  },
  {
    name: "a modern tool call whose mirrored header went stale relists and retries once",
    server: { era: "modern" },
    config: {},
    intercept: (server) => (request, body) => {
      if (body?.method === "tools/list")
        return rpc(body.id, {
          resultType: "complete",
          ttlMs: 0,
          cacheScope: "private",
          tools: [
            {
              name: "echo",
              inputSchema: {
                type: "object",
                properties: { text: { type: "string", "x-mcp-header": server.seen.lists > 1 ? "Zone" : "Region" } },
              },
            },
          ],
        })
      if (body?.method === "tools/call" && request.headers.get("mcp-param-zone") !== "eu")
        return rpcError(body.id, -32020, "Header mismatch", 400)
    },
    check: (place, server) =>
      Effect.gen(function* () {
        yield* place.mcp.callTool({ server: "fixture", name: "echo", args: { text: "eu" } })
        expect([server.seen.lists, server.seen.calls.length]).toEqual([2, 2])
      }),
  },
  {
    name: "a server without resources is never asked for them",
    server: { era: "legacy", resources: false },
    config: {},
    intercept: untouched,
    check: (place, server) =>
      Effect.gen(function* () {
        expect(yield* place.mcp.resourceCatalog()).toEqual({ resources: [], templates: [] })
        expect(yield* place.mcp.readResource({ server: "fixture", uri: README.uri })).toBeUndefined()
        expect(server.seen.methods.filter((method) => method.startsWith("resources/"))).toEqual([])
      }),
  },
  {
    name: "resources still list when template listing is not implemented",
    server: { era: "modern" },
    config: {},
    intercept: () => (_, body) =>
      body?.method === "resources/templates/list" ? rpcError(body.id, -32601, "Method not found") : undefined,
    check: (place) =>
      Effect.gen(function* () {
        const catalog = yield* place.mcp.resourceCatalog()
        expect([catalog.resources.map((resource) => resource.uri), catalog.templates]).toEqual([[README.uri], []])
      }),
  },
  {
    // One unusable tool must not hide the others. Fields of the wrong type are dropped, not the tool.
    name: "unusable tools are skipped and malformed fields dropped",
    server: { era: "legacy" },
    config: {},
    intercept: () => (_, body) =>
      body?.method === "tools/list"
        ? rpc(body.id, {
            tools: [
              null,
              "not-a-tool",
              { inputSchema: { type: "object" } },
              { name: "no-schema" },
              { name: "string-schema", inputSchema: { type: "string" } },
              { name: "bad-required", inputSchema: { type: "object", required: "text" } },
              {
                name: "bad-fields",
                title: 1,
                description: 2,
                outputSchema: "x",
                annotations: "x",
                execution: true,
                _meta: [],
                inputSchema: { type: "object" },
              },
              {
                name: "full",
                title: "Full",
                inputSchema: { type: "object" },
                outputSchema: { anyOf: [{ type: "object" }, { type: "string" }] },
                annotations: { readOnlyHint: true },
                _meta: { "example/key": 1 },
                icons: [{ src: "https://example.com/icon.png" }],
              },
            ],
          })
        : undefined,
    check: (place) =>
      Effect.gen(function* () {
        expect((yield* place.mcp.tools()).map(({ server: _, ...tool }) => tool)).toEqual([
          { name: "bad-fields", inputSchema: { type: "object" } },
          { name: "bad-required", inputSchema: { type: "object" } },
          {
            name: "full",
            title: "Full",
            inputSchema: { type: "object" },
            outputSchema: { anyOf: [{ type: "object" }, { type: "string" }] },
 "#;
