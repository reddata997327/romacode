//! Rust counterpart of the TypeScript module `romacode/packages/core/test/tool-execute.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, beforeAll, describe, expect, test } from "bun:test"
//   import fs from "fs/promises"
//   import path from "path"
//   import { CodeModeDiffs } from "@romacode/core/codemode/diffs"
//   import { CodeModeApi } from "@romacode/core/codemode/api"
//   import { CodeModeTool } from "@romacode/core/codemode/tool"
//   import { ai, LanguageModel } from "@romacode/ai/effect"
//   import { OpenAI } from "@romacode/ai/providers"
//   import { compileRequest } from "@romacode/ai/testing"
//   import { Location } from "@romacode/core/location"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Permission } from "@romacode/core/permission"
//   import { Tool } from "@romacode/core/tool"
//   import { definition, execute } from "@romacode/core/tool/runtime"
//   import { Agent } from "@romacode/schema/agent"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import type { Info } from "@romacode/schema/tool"
//   import { Cause, Context, Deferred, Effect, Fiber, Schema } from "effect"
//   import { TestClock } from "effect/testing"
//   import { codeModeServices } from "./fixture/codemode"
//   import { location } from "./fixture/location"
//   import { tmpdir } from "./fixture/tmpdir"
//   import { it } from "./lib/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const context = {
  sessionID: Session.ID.make("ses_execute"),
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_execute"),
  id: Tool.CallID.make("call_execute"),
  progress: () => Effect.void,
  tool: noToolCalls,
}

const allowAll = permissionService({ assert: () => Effect.void })

const createCodeMode = (
  tools: ReadonlyMap<string, Info>,
  permission = allowAll,
  services?: Context.Context<CodeModeTool.Services>,
  api?: Context.Context<CodeModeTool.Api>,
) =>
  CodeModeTool.create(
    { tools },
    { full: services !== undefined, agents: false },
    (_, tool, input, context) => execute(tool, input, context),
    permission,
    services,
    api,
  )

test("execute takes raw code as freeform text, and Code Mode calls freeform tools with a string", async () => {
  const input = Schema.Struct({ text: Schema.NonEmptyString })
  const send = {
    name: "send",
    description: "Send text",
    input,
    output: Schema.String,
    execute: ({ text }) => Effect.succeed({ output: text }),
  } satisfies Info<typeof input, typeof Schema.String>
  const tools = new Map<string, Info>([
    ["echo", { ...send, name: "echo" }],
    ["send", { ...send, freeform: { type: "text" } }],
  ])
  const codeMode = createCodeMode(tools)
  expect(codeMode.freeform).toEqual({ type: "text", field: "code" })
  expect(CodeModeTool.catalog({ tools }).tools.map((tool) => "signature" in tool && tool.signature)).toEqual([
    "tools.echo({\n  /** @minLength 1 */\n  text: string,\n}): Promise<string>",
    "tools.send(/** @minLength 1 */ text: string): Promise<string>",
  ])
  const calls = await Effect.runPromise(
    codeMode.execute({ code: 'return [await tools.send("first"), await tools.send({text: "second"})]' }, context),
  )
  expect(JSON.parse(calls.output.output)).toEqual(["first", "second"])
  expect(calls.output.toolCalls.map((call) => call.input)).toEqual([{ text: "first" }, { text: "second" }])

  const failed = await Effect.runPromise(
    codeMode.execute({ code: 'await tools.send("first"); await tools.echo({ text: "" })' }, context),
  )
  expect(failed.output.output).toContain('Failed call: echo({"text":""})\nOther calls completed: 1.')
})

test("execute rows cap long input strings, and cut them to a preview once a script's rows hold 1M chars", async () => {
  const input = Schema.Struct({ text: Schema.String })
  const received: Array<number> = []
  const echo = {
    name: "echo",
    description: "Echo text",
    input,
    output: Schema.String,
    execute: ({ text }) => Effect.sync(() => received.push(text.length)).pipe(Effect.as({ output: "ok" })),
  } satisfies Info<typeof input, typeof Schema.String>
  const result = await Effect.runPromise(
    createCodeMode(new Map([["echo", echo]])).execute(
      {
        code: 'for (let i = 0; i < 64; i++) await tools.echo({ text: "x".repeat(20000) })\nawait tools.echo({ text: "short" })',
      },
      context,
    ),
  )
  const texts = result.output.toolCalls.map((call) => call.input?.text)
  expect(received).toEqual([...Array(64).fill(20000), 5])
  expect(texts[0]).toBe(`${"x".repeat(16000)}… [4000 more chars]`)
  expect(texts[62]).toBe(texts[0])
  expect(texts[63]).toBe(`${"x".repeat(200)}… [19800 more chars]`)
  expect(texts[64]).toBe("short")
  expect(result.metadata).toEqual({ toolCalls: result.output.toolCalls })
})

test("with full_codemode, raw-text models set execute's timeout and background on a first line", async () => {
  const base = OpenAI.model("gpt-5.4", { apiKey: "test" })
  const model = LanguageModel.update(base, {
    capabilities: { ...base.capabilities, tools: { ...base.capabilities?.tools, freeform: ["text", "lark", "regex"] } },
  })
  const codeMode = createCodeMode(new Map(), allowAll, codeModeServices(process.cwd()))
  const prepared = await Effect.runPromise(
    compileRequest(
      ai.request({
        model,
        prompt: "Run it.",
        tools: [definition(codeMode)],
      }),
    ),
  )
  const [tool] = prepared.body.tools
  expect(tool).toMatchObject({ type: "custom", name: "execute", format: { type: "grammar", syntax: "lark" } })
  expect(tool.description).toContain(
    "To set the parameters below, start with a `// @options:` line holding a JSON object of them",
  )
  expect(tool.format.definition).toContain('ff_pair: "\\"timeout\\"" " "* ":" " "* /[1-9][0-9]*/')
  expect(tool.format.definition).toContain('| "\\"background\\"" " "* ":" " "* ("true" | "false")')
  // Without `full_codemode` the code is the only parameter, and goes out as plain text.
  const plain = await Effect.runPromise(
    compileRequest(
      ai.request({
        model,
        prompt: "Run it.",
        tools: [definition(createCodeMode(new Map()))],
      }),
    ),
  )
  expect(plain.body.tools[0]).toMatchObject({ type: "custom", name: "execute", format: { type: "text" } })
})

test("with full_codemode, execute names Bun's file APIs instead of ruling out filesystem access", () => {
  const description = createCodeMode(new Map(), allowAll, codeModeServices(process.cwd())).description
  expect(description).toContain(
    "`fetch` is available for HTTP requests, and Bun's file APIs (`Bun.file`, `Bun.write`, `Bun.Glob`) for files, in place of Node's `fs`. Imports and timers are unavailable: there is no `setTimeout` or sleep. All other external access goes through `tools`.",
  )
  expect(description).not.toContain("direct filesystem access")
  expect(description.split("\n")[0]).toBe(
    "Run JavaScript in a confined Code Mode runtime to work with files and data, script tool calls and HTTP requests, and compose their results.",
  )
})

test("canonical execution distinguishes declared, model-only, and raw schema outputs", async () => {
  const declared: Info = {
    name: "declared",
    description: "Declared",
    input: Schema.Struct({ value: Schema.String }),
    output: Schema.Struct({ value: Schema.String }),
    execute: ({ value }) => Effect.succeed({ output: { value } }),
  }
  const modelOnly"#;
