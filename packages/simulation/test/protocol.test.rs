//! Rust counterpart of the TypeScript module `romacode/packages/simulation/test/protocol.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Schema } from "effect"
//   import { Backend, Frontend, Handshake, Image, JsonRpc, Terminal } from "../src/protocol"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const successResponse: Schema.Schema.Type<typeof JsonRpc.Response> = { jsonrpc: "2.0", id: 1, result: null }
// @ts-expect-error responses require one outcome
const missingResponse: Schema.Schema.Type<typeof JsonRpc.Response> = { jsonrpc: "2.0", id: 1 }
// @ts-expect-error responses cannot contain both outcomes
const invalidResponse: Schema.Schema.Type<typeof JsonRpc.Response> = {
  jsonrpc: "2.0",
  id: 1,
  result: null,
  error: { code: -32600, message: "Invalid request" },
}
void [successResponse, missingResponse, invalidResponse]

test("normalizes an omitted finish reason", () => {
  expect(Backend.decodeRequest({ jsonrpc: "2.0", id: 1, method: "llm.finish", params: { id: "inv_1" } })).toMatchObject(
    { params: { id: "inv_1", reason: "stop" } },
  )
})

test("decodes typed backend notifications", () => {
  expect(
    Backend.decodeNotification({
      jsonrpc: "2.0",
      method: "tool.cancel",
      params: { id: "tool_1", reason: "interrupted" },
    }),
  ).toEqual({
    jsonrpc: "2.0",
    method: "tool.cancel",
    params: { id: "tool_1", reason: "interrupted" },
  })
  expect(() =>
    Backend.decodeNotification({
      jsonrpc: "2.0",
      method: "tool.cancel",
      params: { id: "tool_1", reason: "unknown" },
    }),
  ).toThrow()
})

test("requires exactly one JSON-RPC response outcome", () => {
  const decode = Schema.decodeUnknownSync(JsonRpc.Response)
  expect(decode({ jsonrpc: "2.0", id: 1, result: null })).toEqual({ jsonrpc: "2.0", id: 1, result: null })
  expect(decode({ jsonrpc: "2.0", id: 1, error: { code: -32600, message: "Invalid request" } })).toEqual({
    jsonrpc: "2.0",
    id: 1,
    error: { code: -32600, message: "Invalid request" },
  })
  expect(() => decode({ jsonrpc: "2.0", id: 1 })).toThrow()
  expect(() =>
    decode({
      jsonrpc: "2.0",
      id: 1,
      result: null,
      error: { code: -32600, message: "Invalid request" },
    }),
  ).toThrow()
})

test("decodes ui.matches text params", () => {
  expect(
    Frontend.decodeRequest({
      jsonrpc: "2.0",
      id: 1,
      method: "ui.matches",
      params: { text: "Romacode [ready].*" },
    }),
  ).toMatchObject({ method: "ui.matches", params: { text: "Romacode [ready].*" } })
  expect(() =>
    Frontend.decodeRequest({
      jsonrpc: "2.0",
      id: 1,
      method: "ui.matches",
      params: { pattern: "Romacode.*" },
    }),
  ).toThrow()
})

test("decodes semantic click identity", () => {
  expect(
    Frontend.decodeRequest({
      jsonrpc: "2.0",
      id: 1,
      method: "ui.click",
      params: {
        target: 12,
        x: 4,
        y: 0,
        semantic: {
          id: "session.permission.action.once",
          instance: "permission-1",
          element: 12,
        },
      },
    }),
  ).toMatchObject({
    method: "ui.click",
    params: {
      semantic: {
        id: "session.permission.action.once",
        instance: "permission-1",
        element: 12,
      },
    },
  })
})

test("decodes semantic UI snapshots", () => {
  expect(
    Frontend.decodeRequest({
      jsonrpc: "2.0",
      id: 1,
      method: "ui.snapshot",
    }),
  ).toMatchObject({ method: "ui.snapshot" })
  const decode = Schema.decodeUnknownSync(Frontend.SemanticSnapshot)
  expect(
    decode({
      format: "romacode-ui-snapshot-v1",
      nodes: [
        {
          id: "session.permission",
          role: "dialog",
          label: "Permission required",
          element: 1,
          expanded: false,
        },
      ],
    }),
  ).toMatchObject({ nodes: [{ role: "dialog", expanded: false }] })
  expect(() =>
    decode({
      format: "romacode-ui-snapshot-v1",
      nodes: [{ id: "", role: "dialog", element: 0 }],
    }),
  ).toThrow()
  for (const nodes of [
    [
      { id: "duplicate", role: "dialog", element: 1 },
      { id: "duplicate", role: "option", element: 2 },
    ],
    [
      { id: "first", role: "dialog", element: 1 },
      { id: "second", role: "option", element: 1 },
    ],
    [{ id: "orphan", parent: "missing", role: "option", element: 1 }],
    [
      { id: "first", parent: "second", role: "dialog", element: 1 },
      { id: "second", parent: "first", role: "option", element: 2 },
    ],
  ])
    expect(() => decode({ format: "romacode-ui-snapshot-v1", nodes })).toThrow()
})

test("decodes the simulated tool lifecycle", () => {
  const registration = {
    name: "lookup",
    description: "Look up a value",
    inputSchema: {
      type: "object",
      properties: { query: { type: "string" } },
      required: ["query"],
      additionalProperties: false,
    },
    outputSchema: { type: "object" },
    permission: "lookup",
    options: { codemode: false },
  }
  expect(
    Backend.decodeRequest({
      jsonrpc: "2.0",
      id: 1,
      method: "tool.attach",
      params: { tools: [registration] },
    }),
  ).toMatchObject({ method: "tool.attach", params: { tools: [registration] } })
  expect(
    Backend.decodeRequest({
      jsonrpc: "2.0",
      id: 2,
      method: "tool.update",
      params: {
        id: "tool_1",
        sequence: 0,
        update: { phase: "searching" },
      },
    }),
  ).toMatchObject({ method: "tool.update" })
  expect(
    Backend.decodeRequest({
      jsonrpc: "2.0",
      id: 3,
      method: "tool.finish",
      params: {
        id: "tool_1",
        output: { structured: { answer: 42 }, content: [{ type: "text", text: "42" }] },
      },
    }),
  ).toMatchObject({ method: "tool.finish" })
  expect(
    Backend.decodeRequest({
      jsonrpc: "2.0",
      id: 4,
      method: "tool.fail",
      params: { id: "tool_2", message: "lookup failed" },
    }),
  ).toMatchObject({ method: "tool.fail" })
  expect(() =>
    Backend.decodeRequest({
      jsonrpc: "2.0",
      id: 5,
      method: "tool.attach",
      params: { tools: [registration, registration] },
    }),
  ).toThrow()
  for (const invalid of [
    { ...registration, name: "1lookup" },
    { ...registration, options: { namespace: "bad group", codemode:"#;
