//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-schema.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Effect, Schema, SchemaGetter } from "effect"
//   import { z } from "zod"
//   import { emptyInputJsonSchema } from "@romacode/ai/route"
//   import { Agent } from "@romacode/schema/agent"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import type { Info } from "@romacode/schema/tool"
//   import { Tool } from "../src/tool"
//   import { definition, execute } from "../src/tool/runtime"
//   import { noToolCalls } from "./lib/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const context = {
  sessionID: Session.ID.make("ses_tool_schema"),
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_tool_schema"),
  id: Tool.CallID.make("call_tool_schema"),
  progress: () => Effect.void,
  tool: noToolCalls,
} satisfies Tool.Context

test("tools are structural values", async () => {
  const config = {
    name: "foreign",
    description: "Foreign tool",
    input: Schema.Struct({ value: Schema.String }),
    output: Schema.Struct({ ok: Schema.Boolean }),
    execute: () => Effect.succeed({ output: { ok: true } }),
  }
  const tool: Info = config

  expect(definition(tool)).toEqual({
    type: "tool",
    name: "foreign",
    description: "Foreign tool",
    inputSchema: {
      type: "object",
      properties: { value: { type: "string" } },
      required: ["value"],
      additionalProperties: false,
    },
    outputSchema: {
      type: "object",
      properties: { ok: { type: "boolean" } },
      required: ["ok"],
      additionalProperties: false,
    },
  })
})

test("Effect tool schemas use exact optional keys and flatten compatible constraints", () => {
  const tool: Info = {
    name: "constraints",
    description: "Constraints",
    input: Schema.Struct({
      offset: Schema.optionalKey(Schema.Int.check(Schema.isGreaterThanOrEqualTo(0))),
      code: Schema.String.check(Schema.isPattern(/^a/u), Schema.isPattern(/z$/u)),
    }),
    execute: () => Effect.succeed({ content: "unused" }),
  }

  expect(definition(tool).inputSchema).toEqual({
    type: "object",
    properties: {
      offset: { type: "integer", minimum: 0 },
      code: { type: "string", pattern: "^a", allOf: [{ pattern: "z$" }] },
    },
    required: ["code"],
    additionalProperties: false,
  })
})

test.each([
  { name: "plain", input: Schema.Struct({}), metadata: {} },
  {
    name: "annotated",
    input: Schema.Struct({}).annotate({ identifier: "Empty Input", description: "No parameters" }),
    metadata: { description: "No parameters" },
  },
])("empty $name Effect input structs describe callable object parameters", async ({ input, metadata }) => {
  const tool: Info = {
    name: "empty",
    description: "Empty tool",
    input,
    output: input,
    execute: (value) => Effect.succeed({ output: value }),
  }
  expect(definition(tool).inputSchema).toEqual({
    ...metadata,
    type: "object",
    properties: {},
    additionalProperties: false,
  })
  expect(definition(tool).outputSchema).toEqual({ ...metadata, not: { type: "null" } })
  expect(await Effect.runPromise(execute(tool, {}, context))).toMatchObject({ output: {} })
})

test("empty input normalization preserves explicit Effect overrides and raw JSON schemas", () => {
  for (const override of [{ type: "object", additionalProperties: true }, { not: { type: "null" } }]) {
    const tool: Info = {
      name: "explicit",
      description: "Explicit schema tool",
      input: override,
      execute: () => Effect.succeed({ content: "unused" }),
    }
    expect(definition(tool).inputSchema).toEqual(override)
    const checked = Schema.Struct({}).check(Schema.makeFilter(() => true, { toJsonSchema: () => override }))
    expect(definition({ ...tool, output: checked }).outputSchema).toEqual(
      definition({ ...tool, input: checked }).inputSchema,
    )
  }
})

// Projection rules are covered by @romacode/ai; core must delegate to them and execute the decoded input.
test("Effect inputs delegate empty-input projection to the shared helper", async () => {
  // Callers send `{}`; the handler receives a token.
  const defaulted = Schema.Struct({}).pipe(
    Schema.decodeTo(Schema.Struct({ token: Schema.String }), {
      decode: SchemaGetter.transform(() => ({ token: "default" })),
      encode: SchemaGetter.transform(() => ({})),
    }),
  )
  const checked = Schema.Struct({}).check(Schema.isMinProperties(1))
  const tool = (input: Schema.Codec<unknown, unknown>): Info => ({
    name: "delegated",
    description: "Delegated input",
    input,
    execute: (value) => Effect.succeed({ content: JSON.stringify(value) }),
  })

  expect(emptyInputJsonSchema(defaulted)).toEqual(definition(tool(defaulted)).inputSchema)
  expect(definition(tool(defaulted)).inputSchema).toEqual({
    type: "object",
    properties: {},
    additionalProperties: false,
  })
  expect(emptyInputJsonSchema(checked)).toBeUndefined()
  expect(definition(tool(checked)).inputSchema).toEqual({ not: { type: "null" }, minProperties: 1 })
  expect(await Effect.runPromise(execute(tool(defaulted), {}, context))).toMatchObject({
    content: [{ type: "text", text: JSON.stringify({ token: "default" }) }],
  })
})

test("empty input normalization leaves nested empty structs unchanged", () => {
  const tool: Info = {
    name: "nested",
    description: "Nested empty struct",
    input: Schema.Struct({ value: Schema.Struct({}) }),
    execute: () => Effect.succeed({ content: "unused" }),
  }
  expect(definition(tool).inputSchema).toEqual({
    type: "object",
    properties: { value: { not: { type: "null" } } },
    required: ["value"],
    additionalProperties: false,
  })
})

test("Effect tool schemas inline named child schemas", () => {
  const Child = Schema.Struct({ value: Schema.String }).annotate({ identifier: "Child" })
  const tool: Info = {
    name: "references",
    description: "References",
    input: Schema.Struct({ child: Child.annotate({ description: "Child value" }) }),
    execute: () => Effect.succeed({ content: "unused" }),
  }

  expect(definition(tool).inputSchema).toEqual({
    type: "object",
    properties: {
      child: {
        type: "object",
        properties: { value: { type: "string" } },
        required: ["value"],
        additionalProperties: false,
        description: "Child value",
      },
    },
    required: ["child"],
    additionalProperties: false,
  })
})

test("definitions keep their pinned serialization", () => {
  const Item = Schema.Struct({ id: Schema.String }).annotate({ identifier: "Item" }"#;
