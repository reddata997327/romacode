//! Rust counterpart of the TypeScript module `romacode/packages/ai/test/tool-updates.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect, Schema, Stream } from "effect"
//   import {
//   import { toDefinitions } from "../src/tool.js"
//   import { AI } from "../src/index.js"
//   import { Gemini } from "../src/protocols/gemini.js"
//   import { TestLLM } from "../src/testing.js"
//   import { Auth } from "../src/route.js"
//   import { compileRequest } from "../src/route/client.js"
//   import { AnthropicMessages } from "../src/protocols/anthropic-messages.js"
//   import { OpenAIChat } from "../src/protocols/openai-chat.js"
//   import { OpenAIResponses } from "../src/protocols/openai-responses.js"
//   import { gatewayProtocol } from "../src/protocols/utils/gateway-protocol.js"
//   import { GoogleVertexMessages, OpenAI } from "../src/providers.js"
//   import { planToolUpdates, type ToolUpdate } from "../src/tool-updates.js"
//   import { it, testEffect } from "./lib/effect.js"
//   import { dynamicResponse } from "./lib/http.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const defineTool = (name: string, description = `${name} tool`) =>
  ToolDefinition.make({ name, description, inputSchema: { type: "object" } })

const read = defineTool("read")
const edit = defineTool("edit")
const write = defineTool("write")
const jira = defineTool("jira")
const lookup = tool({
  name: "lookup",
  description: "Look something up.",
  input: Schema.Struct({ query: Schema.String }),
  output: Schema.String,
  execute: ({ query }) => Effect.succeed(`found ${query}`),
})

const ALL: ReadonlyArray<ToolUpdate> = ["add", "remove", "replace"]
const updates = (list: ReadonlyArray<ToolUpdate>) => ({ tools: { updates: list } })

const anthropic = (id: string, list?: ReadonlyArray<ToolUpdate>) =>
  AnthropicMessages.route
    .with({ endpoint: { baseURL: "https://api.anthropic.test/v1/" }, auth: Auth.header("x-api-key", "test") })
    .model({ id, capabilities: list === undefined ? undefined : updates(list) })

const openai = (id: string, list?: ReadonlyArray<ToolUpdate>) =>
  OpenAIResponses.route
    .with({ endpoint: { baseURL: "https://api.openai.test/v1/" }, auth: Auth.bearer("test") })
    .model({ id, capabilities: list === undefined ? undefined : updates(list) })

const chat = OpenAIChat.route
  .with({ endpoint: { baseURL: "https://api.openai.test/v1/" }, auth: Auth.bearer("test") })
  .model({ id: "gpt-4.1-mini", capabilities: updates(ALL) })

const gemini = Gemini.route
  .with({
    endpoint: { baseURL: "https://generativelanguage.test/v1beta/" },
    auth: Auth.header("x-goog-api-key", "test"),
  })
  .model({ id: "gemini-3.5-flash", capabilities: updates(ALL) })

const opus5 = anthropic("claude-opus-5", ALL)
const astra = openai("gpt-6-astra", ALL)

const swap = Message.tools({ add: [write], remove: ["edit"] })
const conversation = [Message.user("Fix it."), Message.assistant("Done."), swap, Message.user("Next.")]
const folded = [Message.user("Fix it."), Message.assistant("Done."), Message.user("Next.")]

const names = (request: LLMRequest) => request.tools.map((entry) => entry.name)
const markers = (request: LLMRequest) =>
  request.messages.flatMap((message) =>
    message.role === "system" && message.tools ? [{ add: message.tools.add, remove: message.tools.remove }] : [],
  )
const changes = (add: ReadonlyArray<ToolDefinition>, remove: ReadonlyArray<string> = []) => ({ add, remove })

describe("Message.tools", () => {
  test("builds an empty system message whose tools field round-trips through the schema", () => {
    const message = Message.make(
      Message.tools({ add: [{ name: "write", description: "write tool", inputSchema: { type: "object" } }] }),
    )

    expect(message.role).toBe("system")
    expect(message.content).toEqual([])
    expect(message.tools).toEqual({ add: [write], remove: [] })
    const decoded = Schema.decodeUnknownSync(Message)(Schema.encodeSync(Message)(message))
    expect(decoded.role === "system" && decoded.tools).toEqual({ add: [write], remove: [] })
    expect(decoded.role === "system" && decoded.tools?.add[0]).toBeInstanceOf(ToolDefinition)
  })

  test("stores definitions for tool objects and names for removals", () => {
    const message = Message.make(Message.tools({ add: [lookup], remove: [lookup, read, "edit"] }))

    expect(message.tools).toEqual({ add: toDefinitions([lookup]), remove: ["lookup", "read", "edit"] })
    expect(Message.make(Message.system("Note.")).tools).toBeUndefined()
  })
})

describe("planToolUpdates", () => {
  test("folds every marker in history order on a route without in-place changes", () => {
    const result = planToolUpdates(
      ai.request({
        model: chat,
        tools: [read, edit, lookup],
        messages: [
          Message.user("One."),
          Message.tools({ add: [write, defineTool("edit", "edit v2")] }),
          Message.user("Two."),
          Message.tools({ remove: [lookup, "read"] }),
          { role: "system", content: "Tools changed.", tools: { add: [defineTool("read", "read v2")] } },
        ],
      }),
    )

    expect(result.tools).toEqual([defineTool("edit", "edit v2"), write, defineTool("read", "read v2")])
    expect(result.messages).toEqual([Message.user("One."), Message.user("Two."), Message.system("Tools changed.")])
  })

  test("keeps the request identity without markers", () => {
    const plain = ai.request({ model: opus5, tools: [read], prompt: "hi" })
    expect(planToolUpdates(plain)).toBe(plain)
  })

  const plan = (list: ReadonlyArray<ToolUpdate> | undefined, messages: ReadonlyArray<Message | Message.Input>) =>
    planToolUpdates(ai.request({ model: anthropic("claude-opus-5", list), tools: [read, edit], messages }))
  const history = [
    Message.user("One."),
    Message.tools({ add: [jira] }),
    Message.user("Two."),
    Message.tools({ remove: ["edit"] }),
    Message.user("Three."),
    Message.tools({ add: [write] }),
    Message.user("Four."),
    Message.tools({ add: [defineTool("read", "read v2")] }),
  ]

  test.each([
    ["unset", undefined, ["read", "jira", "write"], []],
    ["empty", [], ["read", "jira", "write"], []],
    ["add", ["add"], ["read", "jira", "write"], []],
    ["add + remove", ["add", "remove"], ["read", "jira", "write"], []],
    [
      "add + replace",
      ["add", "replace"],
      ["read", "jira"],
      [changes([write]), changes([defineTool("read", "read v2")])],
    ],
    ["remove + replace", ["remove", "replace"], ["read", "jira", "write"], [changes([defineTool("read", "read v2")])]],
    [
      "all",
      ALL,
      ["read", "edit"],
      [changes([jira]), changes([], ["edit"]), changes([write]), changes([defineTool("read", "read v2")])],
    ],
  ] as const)("with updates %s, folds up to the last marker the model can't take in place", (_, list, tools, kept) => {
    const result = plan(list, history)
    expect(names(result)).toEqual([...tools])
    expect(markers(result)).toEqual([...kept])
  })

  test("keeps additions after the last removal in place when only additions are supported", () => {"#;
