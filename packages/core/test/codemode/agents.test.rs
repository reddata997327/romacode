//! Rust counterpart of the TypeScript module `romacode/packages/core/test/codemode/agents.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { CodeMode } from "@romacode/codemode"
//   import { CodeModeAgents } from "@romacode/core/codemode/agents"
//   import { CodeModeExecution } from "@romacode/core/codemode/execution"
//   import { Agent } from "@romacode/core/agent"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { SessionSchema } from "@romacode/core/session/schema"
//   import { CallID } from "@romacode/schema/tool"
//   import { Effect, Fiber, Result } from "effect"
//   import { noToolCalls } from "../lib/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const runtime = CodeMode.make({ tools: {}, extensions: [CodeModeAgents.extension] })

// A new object per run: the extension keys its limit state by it, as each execute call does.
const makeExecution = (): CodeModeExecution.Service["Service"] => ({
  sessionID: SessionSchema.ID.make("ses_test"),
  agent: Agent.ID.make("build"),
  messageID: SessionMessage.ID.make("msg_test"),
  id: CallID.make("call_test"),
  progress: () => Effect.void,
  tool: noToolCalls,
  signal: new AbortController().signal,
})

const provide = <A, E>(
  implementation: CodeModeAgents.Implementation | undefined,
  effect: Effect.Effect<A, E, CodeModeAgents.Service | CodeModeExecution.Service>,
  context = makeExecution(),
) =>
  effect.pipe(
    Effect.provideService(
      CodeModeAgents.Service,
      CodeModeAgents.Service.of({ register: () => Effect.void, current: Effect.succeed(implementation) }),
    ),
    Effect.provideService(CodeModeExecution.Service, context),
  )

const executeWith = (implementation: CodeModeAgents.Implementation | undefined, code: string) =>
  Effect.runPromise(provide(implementation, runtime.execute(code)))

// No session: the arguments are checked before agent(), agent.start() or llm() look for one.
const execute = (code: string) => executeWith(undefined, code)

const output = (schema: unknown) => {
  const result = CodeModeAgents.output(schema)
  if (Result.isFailure(result)) throw new Error(result.failure)
  return result.success
}

const makeWorker = (
  id: string,
  overrides: Partial<CodeModeAgents.Worker> = {},
  gate?: CodeModeAgents.TurnGate,
): CodeModeAgents.Worker => {
  const wrap = gate ?? ((effect) => effect)
  return {
    id,
    ask: (input) => wrap(overrides.ask ? overrides.ask(input) : Effect.succeed("done"), input.retries ?? 0),
    jobs: overrides.jobs ?? (() => Effect.succeed([])),
    stop: overrides.stop ?? (() => Effect.void),
    close: overrides.close ?? (() => Effect.void),
  }
}

describe("output and check", () => {
  const findings = output({
    type: "object",
    properties: {
      findings: {
        type: "array",
        items: {
          type: "object",
          properties: { file: { type: "string" }, severity: { enum: ["low", "high"] } },
          required: ["file", "severity"],
        },
      },
    },
    required: ["findings"],
  })

  test("accepts a matching value", () => {
    const value = { findings: [{ file: "a.ts", severity: "high" }] }
    expect(CodeModeAgents.check(findings, value)).toEqual(Result.succeed(value))
  })

  test("names every path to fix, for the model to correct", () => {
    const result = CodeModeAgents.check(findings, { findings: [{ file: 1, severity: "urgent" }, {}] })
    expect(Result.isFailure(result)).toBe(true)
    if (Result.isSuccess(result)) return
    expect(result.failure).toContain("findings[0].file")
    expect(result.failure).toContain("findings[0].severity")
    expect(result.failure).toContain("findings[1]")
  })

  test("wraps a non-object root for the model and unwraps it for the script", () => {
    const schema = output({
      type: "array",
      items: { type: "object", properties: { file: { type: "string" } }, required: ["file"] },
    })
    expect(schema.wrapped).toBe(true)
    expect(schema.json.required).toEqual(["value"])
    expect(CodeModeAgents.check(schema, { value: [{ file: "a.ts" }] })).toEqual(Result.succeed([{ file: "a.ts" }]))
  })

  test("keeps pattern in JSON Schema for the model without failing compilation", () => {
    const schema = output({
      type: "object",
      properties: {
        code: { type: "string", pattern: "^[A-Z]{3}$" },
        count: { type: "integer", minimum: 0 },
      },
      required: ["code", "count"],
    })
    expect(CodeModeAgents.check(schema, { code: "ABC", count: 1 })).toEqual(Result.succeed({ code: "ABC", count: 1 }))
    expect(Result.isFailure(CodeModeAgents.check(schema, { code: "ABC", count: -1 }))).toBe(true)
  })

  test("rejects what is not a usable schema before any model call", () => {
    expect(Result.isFailure(CodeModeAgents.output("findings"))).toBe(true)
    expect(Result.isFailure(CodeModeAgents.output([{ type: "string" }]))).toBe(true)
  })
})

describe("agent(), agent.start() and llm() arguments", () => {
  const failure = async (code: string) => {
    const result = await execute(code)
    if (result.ok) throw new Error("expected failure")
    return result.error.message
  }

  test("an empty prompt, unknown option or bad schema fails with what to change", async () => {
    expect(await failure(`await agent("x")`)).toContain("not available in this session")
    expect(await failure(`await agent("")`)).toContain("non-empty prompt")
    expect(await failure(`await agent("x", { shema: {} })`)).toContain(
      "valid options: agent, model, effort, label, schema, retries",
    )
    const startInvalid = await failure(`await agent.start({ unknown: true })`)
    expect(startInvalid).toContain("agent.start() options are invalid")
    expect(startInvalid).toContain("valid options: agent, model, effort, label")
    expect(await failure(`await llm("x", { schema: "string" })`)).toContain("schema must be a JSON Schema object")
    expect(await failure(`await llm("x", { effort: "turbo" })`)).toContain("valid options:")
  })

  test("exposes agent.start on agent and removes the separate agents global", async () => {
    const result = await execute(`return [typeof agent, typeof agent.start, typeof agents]`)
    expect(result).toMatchObject({ ok: true, value: ["function", "function", "undefined"] })
    expect(CodeModeAgents.display("agent.start", [{ label: "worker", agent: "explore" }])).toEqual({
      label: "worker",
      agent: "explore",
    })
  })

  test("handle.ask() validates prompt, options, retries, and schema", async () => {
    const impl: CodeModeAgents.Implementation = {
      agent: {
        start: () => Effect.succeed({ childSessionID: "ses_child" }),
        wait: () => Effect.succeed("done"),
        cancel"#;
