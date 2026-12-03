//! Rust counterpart of the TypeScript module `romacode/packages/core/test/codemode-execute-options.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { CodeMode } from "@romacode/codemode"
//   import { Agent } from "@romacode/core/agent"
//   import { CodeModeJob } from "@romacode/core/codemode/job"
//   import { CodeModeTool } from "@romacode/core/codemode/tool"
//   import { Database } from "@romacode/core/database/database"
//   import { AppNodeBuilder } from "@romacode/core/effect/app-node-builder"
//   import { Flag } from "@romacode/core/flag"
//   import { Job } from "@romacode/core/job"
//   import { Location } from "@romacode/core/location"
//   import type { Permission } from "@romacode/core/permission"
//   import { AbsolutePath } from "@romacode/core/schema"
//   import { Session } from "@romacode/core/session"
//   import { SessionMessage } from "@romacode/core/session/message"
//   import { Tool } from "@romacode/core/tool"
//   import { ToolOutput } from "@romacode/core/tool-output"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { Global } from "@romacode/util/global"
//   import { Context, DateTime, Deferred, Effect, Fiber, Layer, Schema, Scope } from "effect"
//   import { TestClock } from "effect/testing"
//   import { testEffect } from "./lib/effect"
//   import { executeTool, noToolCalls } from "./lib/tool"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const flags = Flag.testLayer([], { overrides: "full_codemode" })

const it = testEffect(
  Layer.mergeAll(
    AppNodeBuilder.build(LayerNode.group([Job.node, Database.node, Global.node, Tool.node]), [
      Flag.node.replace(flags),
      Location.node.replace(Location.boundNode({ directory: AbsolutePath.make("/project") })),
    ]),
    flags,
    Layer.mock(ToolOutput.Service, { truncate: (result) => Effect.succeed(result) }),
  ),
)

const tool = (full: boolean) =>
  CodeModeTool.create(
    { tools: new Map(), namespaces: new Map() },
    { full, agents: false },
    () => Effect.die("unused"),
    {} as Permission.Interface,
    full ? (Context.empty() as never) : undefined,
  )

const context = (sessionID: string): Tool.Context => ({
  sessionID: Session.ID.make(sessionID),
  agent: Agent.ID.make("build"),
  messageID: "msg_test" as never,
  id: Tool.CallID.make("call_test"),
  progress: () => Effect.void,
  tool: noToolCalls,
})

const script = (ms: number) => () =>
  Effect.sleep(ms).pipe(
    Effect.as<Tool.NormalizedResult>({ content: [{ type: "text", text: "done" }], output: "done", metadata: {} }),
  )

const harness = Effect.gen(function* () {
  const jobs = yield* Job.Service
  const notices: Array<{ text: string; metadata?: Record<string, unknown> }> = []
  const notified = yield* Deferred.make<void>()
  const blocking = yield* Deferred.make<void>()
  const run = yield* CodeModeJob.make(
    // Resolves once the call starts its blocking wait, whose timeout is forked in the same step.
    { ...jobs, block: (input) => Deferred.succeed(blocking, undefined).pipe(Effect.andThen(jobs.block(input))) },
    (input) =>
      Effect.sync(() => notices.push(input)).pipe(
        Effect.andThen(Deferred.succeed(notified, undefined)),
        Effect.as({
          type: "synthetic" as const,
          payload: { text: input.text, description: input.description, metadata: input.metadata },
          delivery: "queue" as const,
          id: input.id ?? SessionMessage.ID.create(),
          sessionID: input.sessionID,
          time: { created: DateTime.makeUnsafe(0) },
        }),
      ),
    yield* Scope.make(),
  )
  if (!run) throw new Error("no job runner")
  return { jobs, run, notices, notified, blocking }
})

describe("execute timeout and background", () => {
  it.effect("has only code without full_codemode", () =>
    Effect.sync(() => {
      expect(tool(false).input).toBe(CodeMode.Input)
      expect(Object.keys(tool(false).input.fields)).toEqual(["code"])
      expect(tool(false).description).not.toContain("background")
      expect(() =>
        Schema.decodeUnknownSync(tool(false).input, { onExcessProperty: "error" })({ code: "1", background: true }),
      ).toThrow()
    }),
  )

  it.effect("adds timeout and background with full_codemode", () =>
    Effect.sync(() => {
      expect(Object.keys(tool(true).input.fields)).toEqual(["code", "timeout", "background"])
      expect(Schema.decodeUnknownSync(CodeModeTool.FullInput)({ code: "1", timeout: 3000, background: true })).toEqual({
        code: "1",
        timeout: 3000,
        background: true,
      })
      expect(() => Schema.decodeUnknownSync(CodeModeTool.FullInput)({ code: "1", timeout: 0 })).toThrow()
      expect(() => Schema.decodeUnknownSync(CodeModeTool.FullInput)({ code: "1", timeout: 1.5 })).toThrow()
      expect(tool(true).description).toContain("do not poll")
    }),
  )

  it.effect("a foreground timeout moves the script to the background, where it finishes and notifies", () =>
    Effect.gen(function* () {
      const h = yield* harness
      const fiber = yield* h.run(context("ses_fg"), script(600), { timeout: 150 }).pipe(Effect.forkChild)
      yield* Deferred.await(h.blocking)
      yield* TestClock.adjust("149 millis")
      expect(fiber.pollUnsafe()).toBeUndefined()
      yield* TestClock.adjust("1 millis")
      const result = yield* Fiber.join(fiber)
      expect(result.metadata?.jobID).toBeDefined()
      expect((yield* h.jobs.get(String(result.metadata?.jobID)))?.status).toBe("running")
      yield* TestClock.adjust("600 millis")
      yield* Deferred.await(h.notified)
      expect(h.notices[0]?.metadata).toMatchObject({ jobID: result.metadata?.jobID, state: "completed" })
      expect(h.notices[0]?.text).toContain("done")
    }),
  )

  it.live("a foreground script that finishes within its timeout returns its result", () =>
    Effect.gen(function* () {
      const h = yield* harness
      const result = yield* h.run(context("ses_fast"), script(20), { timeout: 1000 })
      expect(result.metadata?.jobID).toBeUndefined()
      expect(result.content).toEqual([{ type: "text", text: "done" }])
    }),
  )

  it.live("a background script with a timeout returns at once and is not stopped", () =>
    Effect.gen(function* () {
      const h = yield* harness
      const result = yield* h.run(context("ses_bg_timeout"), script(300), { background: true, timeout: 50 })
      expect((yield* h.jobs.get(String(result.metadata?.jobID)))?.status).toBe("running")
      yield* Deferred.await(h.notified)
      expect(h.notices[0]?.metadata).toMatchObject({ jobID: result.metadata?.jobID, state: "completed" })
      expect(h.notices[0]?.text).toContain("done")
    }),
  )
  it.effect("a background call with bad syntax or invalid input fails on this call and starts no job", () =>
    Effect.gen(function* () {
      const h = yield* harness
      const tools = yield* Tool.Service
      const run = (input: Record<string, unknown>) =>
        executeTool(
          tools,
          {
            sessionID: Session.ID.make("ses_bg_syntax"),
            agent: Agent.ID.make("build"),
            messageID: SessionMessage.ID.create(),
            call: { type: "tool-call", id: "call-execute", name: "execute", input },
          },
          { mode: { full: true, agents: false }, services: Context.empty() as never },
        )
      for (const code of ["const x: string = 1", "return (", "   "]) {
        const foreground"#;
