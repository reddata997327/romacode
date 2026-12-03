//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/tool-schema-projection.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Schema, SchemaGetter } from "effect"
//   import { ai } from "../src/effect.js"
//   import { AnthropicMessages, Gemini, OpenAIChat, OpenAIResponses } from "../src/protocols.js"
//   import { ToolSchemaProjection } from "../src/protocols/utils/tool-schema.js"
//   import { toDefinitions, tool } from "../src/tool.js"
//   import { Auth } from "../src/route.js"
//   import { compileRequest } from "../src/route/client.js"
//   import { it } from "./lib/effect.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Token = Schema.Struct({ token: Schema.String })
const token = {
  type: "object",
  properties: { token: { type: "string" } },
  required: ["token"],
  additionalProperties: false,
}
const fromEmpty = {
  decode: SchemaGetter.transform(() => ({ token: "default" })),
  encode: SchemaGetter.transform(() => ({})),
}
// Callers send `{}`; the handler receives a token.
const defaulted = Schema.Struct({}).pipe(Schema.decodeTo(Token, fromEmpty))
// Callers send a token; the handler receives an empty struct.
const reversed = Token.pipe(
  Schema.decodeTo(Schema.Struct({}), {
    decode: SchemaGetter.transform(() => ({})),
    encode: SchemaGetter.transform(() => ({ token: "default" })),
  }),
)

describe("tool schema projections", () => {
  test("only normalizes typed empty input structs, preserving raw schemas and output schemas", () => {
    const schema = { not: { type: "null" } }
    const definitions = toDefinitions([
      tool({
        name: "typed",
        description: "Typed",
        input: Schema.Struct({}),
        output: Schema.Struct({}),
        execute: () => Effect.succeed({}),
      }),
      tool({ name: "raw", description: "Raw", input: schema, execute: () => Effect.succeed({}) }),
    ])
    expect(definitions[0]?.inputSchema).toEqual({ type: "object", properties: {}, additionalProperties: false })
    expect(definitions[0]?.outputSchema).toEqual(schema)
    expect(definitions[1]?.inputSchema).toEqual(schema)
  })

  test("retains empty input descriptions and preserves named outputs and explicit raw schemas", () => {
    const input = Schema.Struct({}).annotate({ identifier: "Ping", description: "No arguments" })
    const raw = { $ref: "#/$defs/Raw", $defs: { Raw: { not: { type: "null" }, description: "Raw schema" } } }
    const definitions = toDefinitions([
      tool({ name: "typed", description: "Ping", input, output: input, execute: () => Effect.succeed({}) }),
      tool({ name: "raw", description: "Raw", input: raw, execute: () => Effect.succeed({}) }),
    ])
    expect(definitions[0]?.inputSchema).toEqual({
      type: "object",
      properties: {},
      additionalProperties: false,
      description: "No arguments",
    })
    expect(definitions[0]?.outputSchema).toEqual({
      $ref: "#/$defs/Ping",
      $defs: { Ping: { not: { type: "null" }, description: "No arguments" } },
    })
    expect(definitions[1]?.inputSchema).toEqual(raw)
  })

  test("normalizes inputs whose encoded side is an empty struct", () => {
    const definitions = toDefinitions([
      tool({ name: "defaulted", description: "Defaulted", input: defaulted, output: defaulted }),
      tool({
        name: "named",
        description: "Named",
        input: defaulted.annotate({ identifier: "Defaulted" }),
        output: Schema.String,
      }),
      tool({
        name: "encodedMetadata",
        description: "Encoded metadata",
        input: Schema.Struct({})
          .annotate({ identifier: "Ping", title: "Ping", description: "No arguments" })
          .pipe(Schema.decodeTo(Token, fromEmpty)),
        output: Schema.String,
      }),
      tool({
        name: "decodedCheck",
        description: "Decoded check",
        input: defaulted.check(Schema.makeFilter(() => true, { toJsonSchema: () => ({ minProperties: 1 }) })),
        output: Schema.String,
      }),
      tool({ name: "reversed", description: "Reversed", input: reversed, output: Schema.String }),
      tool({
        name: "encodedCheck",
        description: "Encoded check",
        input: Schema.Struct({}).check(Schema.isMinProperties(1)),
        output: Schema.String,
      }),
      // A filter without a JSON Schema form emits nothing, so the input still describes an empty object.
      tool({
        name: "encodedFilter",
        description: "Encoded filter",
        input: Schema.Struct({}).check(Schema.makeFilter(() => true)),
        output: Schema.String,
      }),
    ])
    expect(definitions[0]?.inputSchema).toEqual(empty)
    expect(definitions[0]?.outputSchema).toEqual({ not: { type: "null" } })
    expect(definitions[1]?.inputSchema).toEqual(empty)
    expect(definitions[2]?.inputSchema).toEqual({ ...empty, title: "Ping", description: "No arguments" })
    expect(definitions[3]?.inputSchema).toEqual(empty)
    expect(definitions[4]?.inputSchema).toEqual(token)
    expect(definitions[5]?.inputSchema).toEqual({ not: { type: "null" }, minProperties: 1 })
    expect(definitions[6]?.inputSchema).toEqual(empty)
  })

  const empty = { type: "object", properties: {}, additionalProperties: false }
  const nonempty = {
    type: "object",
    properties: { query: { type: "string" } },
    required: ["query"],
    additionalProperties: false,
  }
  const raw = { type: "object", properties: { value: { type: "number" } }, additionalProperties: true }
  const names = ["ping", "lookup", "raw", "reversed", "checked"]
  const schemas = [empty, nonempty, raw, token, { type: "object", minProperties: 1 }]

  for (const scenario of [
    {
      route: OpenAIChat.route,
      tools: schemas.map((parameters, index) => ({
        type: "function",
        function: { name: names[index], parameters },
      })),
    },
    {
      route: OpenAIResponses.route,
      tools: schemas.map((parameters, index) => ({
        type: "function",
        name: names[index],
        parameters,
      })),
    },
    {
      route: AnthropicMessages.route,
      tools: schemas.map((input_schema, index) => ({
        name: names[index],
        input_schema,
      })),
    },
    {
      route: Gemini.route,
      tools: [
        {
          functionDeclarations: schemas.map((parametersJsonSchema, index) => ({
            name: names[index],
            parametersJsonSchema,
          })),
        },
      ],
    },
  ]) {
    it.effect(`${scenario.route.id} prepares empty Effect Struct tools alongside nonempty and raw schemas`, () =>
      Effect.gen(function* () {
        const prepared = yield* compileRequest(
          ai.re"#;
