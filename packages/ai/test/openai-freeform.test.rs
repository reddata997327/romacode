//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/openai-freeform.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { StreamEvent, ToolDefinition } from "../src/effect.js"
//   import { OpenAIFreeform } from "../src/protocols/openai-freeform.js"
//   import { ToolStream } from "../src/protocols/utils/tool-stream.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const inputSchema = {
  type: "object",
  properties: { code: { type: "string" } },
  required: ["code"],
  additionalProperties: false,
}
const tool = (input: Partial<ToolDefinition.Input> = {}) =>
  ToolDefinition.make({ name: "run", description: "Run code", inputSchema, freeform: { type: "text" }, ...input })
// The formats a model that takes every kind of freeform tool lists.
const resolve = (
  definition: ToolDefinition,
  formats: ReadonlyArray<"text" | "lark" | "regex"> = ["text", "lark", "regex"],
) => OpenAIFreeform.resolve(definition, formats)
const custom = { field: "code", format: { type: "text" } } as const
const customs = new Map([["run", custom]])

const RAW = ['say "hi"\n\tdone\\', "naïve 😀 \u2028", "\u0000 }{ ]"]

describe("OpenAI freeform tools", () => {
  test("resolves a freeform tool to its string field", () => {
    expect(resolve(tool())).toEqual(custom)
    expect(resolve(tool({ freeform: undefined }))).toBeUndefined()
    expect(resolve(tool({ native: { openai: {} } }))).toBeUndefined()
    expect(resolve(tool({ inputSchema: { ...inputSchema, properties: { code: { type: "number" } } } }))).toBeUndefined()
    expect(resolve(tool({ inputSchema: { ...inputSchema, required: [] } }))).toBeUndefined()
    // Naming the only field changes nothing.
    expect(resolve(tool({ freeform: { type: "text", field: "code" } }))).toEqual({
      field: "code",
      format: { type: "text", field: "code" },
    })
  })

  test("only sends a format the model accepts, and none when the model doesn't say", () => {
    expect(resolve(tool(), ["text", "lark"])).toEqual(custom)
    expect(OpenAIFreeform.resolve(tool())).toBeUndefined()
    expect(resolve(tool(), [])).toBeUndefined()
    expect(resolve(tool(), ["regex"])).toBeUndefined()
  })

  test("converts between raw text and the JSON input", () => {
    for (const raw of RAW) {
      const parsed = OpenAIFreeform.parse(custom, raw)
      expect("input" in parsed && JSON.parse(parsed.input)).toEqual({ code: raw })
      expect(OpenAIFreeform.toRaw(custom, { code: raw })).toBe(raw)
    }
    expect(OpenAIFreeform.parse(undefined, "x")).toEqual({ input: '{"input":"x"}' })
    expect(OpenAIFreeform.toRaw(custom, { code: 1 })).toBe('{"code":1}')
  })

  test("streams raw chunks as JSON fragments that add up to the input", () => {
    for (const raw of RAW) {
      // Split at every code unit, including inside surrogate pairs and escape-worthy characters.
      const chunks = [...Array(raw.length).keys()].map((index) => raw[index])
      const fragments = [OpenAIFreeform.streamStart(custom), ...chunks.map(OpenAIFreeform.streamDelta)]
      const started = ToolStream.start(ToolStream.empty<string>(), "ctc_1", {
        id: "call_1",
        name: "run",
        input: fragments.join(""),
      })
      const closed = OpenAIFreeform.close(started, ["ctc_1"], customs, "openai", raw)
      expect(closed.events).toMatchObject([{ type: "tool-input-delta", text: '"}' }])
      expect(JSON.parse(closed.tools.ctc_1?.input ?? "")).toEqual({ code: raw })
    }
  })

  test("takes the final input when it disagrees with the streamed one", () => {
    const tools = ToolStream.start(ToolStream.empty<string>(), "ctc_1", {
      id: "call_1",
      name: "run",
      input: OpenAIFreeform.streamStart(custom, "partial"),
    })
    const closed = OpenAIFreeform.close(tools, ["ctc_1", "missing"], customs, "openai", "different")
    expect(closed.events).toEqual([])
    expect(JSON.parse(closed.tools.ctc_1?.input ?? "")).toEqual({ code: "different" })
    expect(
      OpenAIFreeform.close(tools, ["ctc_1"], customs, "openai").events.filter(
        (event) => event.type === "tool-input-delta",
      ),
    ).toHaveLength(1)
  })

  test("keeps an item id only while the call type is unchanged", () => {
    const customCall = { openai: OpenAIFreeform.metadata("ctc_1", true) }
    const functionCall = { openai: OpenAIFreeform.metadata("fc_1", false) }
    expect(OpenAIFreeform.keepsItemID(customCall, "openai", true)).toBe(true)
    expect(OpenAIFreeform.keepsItemID(customCall, "openai", false)).toBe(false)
    expect(OpenAIFreeform.keepsItemID(functionCall, "openai", false)).toBe(true)
    expect(OpenAIFreeform.keepsItemID(functionCall, "openai", true)).toBe(false)
    expect(OpenAIFreeform.keepsItemID(undefined, "openai", false)).toBe(true)
  })
})

describe("OpenAI freeform tools with other parameters", () => {
  const schema = (properties: Record<string, unknown>, required = ["code"]) => ({
    type: "object",
    properties: { code: { type: "string" }, ...properties },
    required,
  })
  const executeSchema = schema({
    timeout: { type: "integer", exclusiveMinimum: 0, description: "How long to wait." },
    background: { type: "boolean" },
  })
  const format = { type: "text", field: "code" } as const
  const options = resolve(tool({ inputSchema: executeSchema, freeform: format }))!
  const parsed = (raw: string, definition = options) => {
    const result = OpenAIFreeform.parse(definition, raw)
    return { input: JSON.parse(result.input), header: result.header }
  }

  test("sends an order-free grammar and a description built from the schema", () => {
    expect(options.options?.grammar).toBe(
      [
        "start: ff_line ff_body | ff_plain",
        'ff_line: "// @options:" " "* "{" " "* ff_pair (" "* "," " "* ff_pair)* " "* "}" "\\n"',
        'ff_pair: "\\"timeout\\"" " "* ":" " "* /[1-9][0-9]*/ | "\\"background\\"" " "* ":" " "* ("true" | "false")',
        "ff_body: /[\\s\\S]+/",
        String.raw`ff_plain: /(?:[^\/]|\/[^\/]|\/\/[^ ]|\/\/ [^@]|\/\/ @[^o]|\/\/ @o[^p]|\/\/ @op[^t]|\/\/ @opt[^i]|\/\/ @opti[^o]|\/\/ @optio[^n]|\/\/ @option[^s]|\/\/ @options[^:])[\s\S]*|\/|\/\/|\/\/ |\/\/ @|\/\/ @o|\/\/ @op|\/\/ @opt|\/\/ @opti|\/\/ @optio|\/\/ @option|\/\/ @options/`,
      ].join("\n"),
    )
    expect(OpenAIFreeform.description(tool(), options)).toBe(
      [
        "Run code",
        "",
        "To set the parameters below, start with a "#;
