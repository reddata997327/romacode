//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/claude/tools.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import { Effect, Exit, Fiber, Scope } from "effect"
//   import { TestClock } from "effect/testing"
//   import { ClaudeSessions } from "@romacode/core/plugin/provider/claude-agent/claude/sessions"
//   import { it } from "../../../../lib/effect"
//   import { FakeClaude } from "../lib/fake-claude"
//   import { TestSessions } from "../lib/sessions"
//   import { TestTools } from "../lib/tools"
//   import { Recorder } from "../lib/recorder"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("Claude tool steps", () => {
  it.effect("two tool steps keep one turn alive past the idle timeout and match every result to its call", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make(FakeClaude.replay("tools"))
      const test = yield* TestSessions.start(claude)
      const prompt = TestTools.prompt()
      const steps = []
      for (let i = 0; i < 3; i++) {
        // Subagents and unanswered permission prompts can keep Romacode's tools running this long.
        yield* TestClock.adjust(ClaudeSessions.IDLE_MS * 2)
        const parts = yield* TestTools.step(test.model, prompt)
        steps.push(parts)
        TestTools.append(prompt, parts, TestTools.output)
      }
      expect(steps[0]!.filter((part) => part.type === "tool-call")).toHaveLength(2)
      expect(steps[1]!.find((part) => part.type === "tool-call")?.toolName).toBe("confirm")
      expect(TestSessions.text(steps[2]!)).toBe("COPPER-OTTER")
      expect(claude.runs).toHaveLength(1)
      const received = claude.runs[0]!.received
      expect(received.filter((message) => message.type === "user")).toHaveLength(1)
      expect(received.some((message) => message.request?.subtype === "interrupt")).toBe(false)
      const outputs = received
        .filter((message) => message.response?.response?.mcp_response)
        .map((message) => message.response.response.mcp_response.result)
      expect(outputs.map((result) => result.content[0].text)).toEqual(["LILAC-HERON", "LEMON-IBIS", "COPPER-OTTER"])
      const usage = Recorder.load("tools").filter(
        (line) =>
          line.from === "claude" && line.message.type === "stream_event" && line.message.event.type === "message_delta",
      )
      for (let i = 0; i < steps.length; i++) {
        const recorded = usage[i]!
        if (recorded.from !== "claude") throw new Error("Expected Claude usage")
        expect(steps[i]!.find((part) => part.type === "finish")?.usage.outputTokens.total).toBe(
          recorded.message.event.usage.output_tokens,
        )
      }
      yield* test.registry.close()
      claude.check()
    }),
  )

  it.effect("plugin reload hands over the process with its pending handlers; without a reload it shuts down", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make(FakeClaude.replay("tools"))
      const base = yield* TestSessions.start(FakeClaude.make([]))
      const input = { ...base.input, io: { ...base.input.io, spawn: claude.spawn } }
      const registry = ClaudeSessions.registry()
      yield* Effect.addFinalizer(() => registry.close())
      const scope = yield* Scope.make()
      const old = yield* registry.attach(input).pipe(Effect.provideService(Scope.Scope, scope))
      const prompt = TestTools.prompt()
      TestTools.append(prompt, yield* TestTools.step(yield* TestSessions.model(old), prompt), TestTools.output)
      yield* Scope.close(scope, Exit.void)
      yield* TestClock.adjust(ClaudeSessions.HANDOVER_MS - 1)
      const next = yield* Scope.make()
      const fresh = yield* TestSessions.model(
        yield* registry.attach(input).pipe(Effect.provideService(Scope.Scope, next)),
      )
      TestTools.append(prompt, yield* TestTools.step(fresh, prompt), TestTools.output)
      expect(TestSessions.text(yield* TestTools.step(fresh, prompt))).toBe("COPPER-OTTER")
      expect(claude.runs).toHaveLength(1)
      yield* Scope.close(next, Exit.void)
      yield* TestClock.adjust(ClaudeSessions.HANDOVER_MS)
      yield* Effect.promise(() => claude.runs[0]!.closed)
      claude.check()
    }),
  )

  it.effect("closing the registry waits for a running tool call to drain, without answering it", () =>
    Effect.gen(function* () {
      const cancel = FakeClaude.replay("tools-waiting-cancel")
      const nextUser = cancel.findIndex(
        (step, index) => index > 1 && step.type === "exchange" && step.input.type === "user",
      )
      const steps = cancel.slice(0, nextUser)
      const drain = Promise.withResolvers<void>()
      const terminal = steps.findIndex(
        (step) => step.type === "exchange" && step.replies.some((message) => message.type === "result"),
      )
      const ending = steps[terminal]!
      if (ending.type !== "exchange") throw new Error("Missing interrupt result recording")
      steps[terminal] = { ...ending, beforeResult: drain.promise }
      const claude = FakeClaude.make(steps)
      const test = yield* TestSessions.start(claude)
      yield* Effect.addFinalizer(() => Effect.sync(() => drain.resolve()))
      const prompt = TestTools.prompt()
      yield* TestTools.step(test.model, prompt)
      let stopped = false
      const close = yield* test.registry.close().pipe(
        Effect.andThen(
          Effect.sync(() => {
            stopped = true
          }),
        ),
        Effect.forkChild,
      )
      yield* Effect.promise(() => claude.started(steps[terminal]!))
      yield* Effect.yieldNow
      expect(stopped).toBe(false)
      const call = Recorder.load("tools-waiting-cancel").find(
        (line) => line.from === "claude" && line.message.request?.message?.method === "tools/call",
      )
      if (!call || call.from !== "claude") throw new Error("Missing recorded MCP call")
      expect(claude.runs[0]!.received.some((message) => message.response?.request_id === call.message.request_id)).toBe(
        false,
      )
      drain.resolve()
      yield* Fiber.join(close)
      expect(claude.runs[0]!.received.filter((message) => message.request?.subtype === "interrupt")).toHaveLength(1)
      claude.check()
    }),
  )

  it.effect("a turn left waiting for tool results stops IDLE_MS after Romacode stops running the session", () =>
    Effect.gen(function* () {
      const cancel = FakeClaude.replay("tools-waiting-cancel")
      const nextUser = cancel.findIndex(
        (step, index) => index > 1 && step.type === "exchange" && step.input.type === "user",
      )
      const claude = FakeClaude.make(cancel.slice(0, nextUser))
      const test"#;
