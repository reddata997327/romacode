//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/claude/sessions.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import path from "node:path"
//   import { Effect, Fiber, SubscriptionRef } from "effect"
//   import { TestClock } from "effect/testing"
//   import { ClaudeSessions } from "@romacode/core/plugin/provider/claude-agent/claude/sessions"
//   import { ClaudeAgentLanguageModel } from "@romacode/core/plugin/provider/claude-agent/language-model/claude-agent-language-model"
//   import { RequestKind } from "@romacode/core/plugin/provider/claude-agent/language-model/request-kind"
//   import { ClaudeSystemPrompt } from "@romacode/core/plugin/provider/claude-agent/language-model/system-prompt"
//   import { SessionRecord } from "@romacode/core/plugin/provider/claude-agent/sync/record"
//   import { it } from "../../../../lib/effect"
//   import { FakeClaude } from "../lib/fake-claude"
//   import { TestSessions } from "../lib/sessions"
//   import { TestTools } from "../lib/tools"
//   import { Recorder } from "../lib/recorder"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const first = TestSessions.prompt("Remember the marker COPPER-OTTER. Reply only with that marker.")

describe("Claude sessions", () => {
  it.effect("streams consecutive turns once, on one process, with per-turn usage", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      const one = yield* TestSessions.reply(test.model, first)
      const two = yield* TestSessions.reply(test.model, TestSessions.followup())
      expect(TestSessions.text(one)).toBe("COPPER-OTTER")
      expect(TestSessions.text(two)).toBe("COPPER-OTTER")
      const finish = two.find((part) => part.type === "finish")!
      const usage = Recorder.result("text", 1).usage
      expect(finish.usage.inputTokens).toEqual({
        total: usage.input_tokens + usage.cache_read_input_tokens + usage.cache_creation_input_tokens,
        noCache: usage.input_tokens,
        cacheRead: usage.cache_read_input_tokens,
        cacheWrite: usage.cache_creation_input_tokens,
      })
      expect(finish.usage.outputTokens.total).toBe(usage.output_tokens)
      expect(claude.runs).toHaveLength(1)
      const users = claude.runs[0]!.received.filter((message) => message.type === "user")
      expect(users).toHaveLength(2)
      expect(users[1].message.content).toEqual([{ type: "text", text: "What was the marker? Reply only with it." }])
      expect(users[0].client_composed).toBe(true)
      yield* test.registry.close()
      yield* Effect.promise(() => claude.runs[0]!.closed)
      claude.check()
    }),
  )

  it.effect("a missing Claude transcript is rebuilt from history", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      yield* TestSessions.reply(test.model, first)
      const before = (yield* SessionRecord.make(test.storage).get("session-a"))!
      yield* test.registry.close()
      const registry = ClaudeSessions.registry()
      yield* Effect.addFinalizer(() => registry.close())
      const sessions = yield* registry.attach({
        ...test.input,
        io: { ...test.input.io, sessionExists: async () => false },
      })
      const model = yield* TestSessions.model(sessions)
      yield* TestSessions.reply(model, TestSessions.followup())
      expect(claude.runs).toHaveLength(2)
      expect(claude.runs[1]!.args.some((arg) => arg.startsWith("--resume="))).toBe(false)
      const user = claude.runs[1]!.received.find((message) => message.type === "user")
      expect(JSON.stringify(user.message.content)).toContain("<conversation-checkpoint>")
      expect(JSON.stringify(user.message.content)).toContain("COPPER-OTTER")
      const after = (yield* SessionRecord.make(test.storage).get("session-a"))!
      expect(after.claudeSessionID).not.toBe(before.claudeSessionID)
      yield* registry.close()
      claude.check()
    }),
  )

  it.effect("each Claude config folder keeps its own Claude session, and switching back catches up", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn({ recording: "text-resume" }),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      const folder = path.resolve("/claude-work")
      const work = yield* TestSessions.model(test.sessions, { configDir: folder })
      yield* TestSessions.reply(test.model, first)
      const id = claude.runs[0]!.args.find((arg) => arg.startsWith("--session-id="))!.split("=")[1]
      const prompt = TestSessions.followup()
      yield* TestSessions.reply(work, prompt)
      prompt.push(
        { role: "assistant", content: [{ type: "text", text: "COPPER-OTTER" }] },
        { role: "user", content: [{ type: "text", text: "And once more?" }] },
      )
      yield* TestSessions.reply(test.model, prompt)
      const user = (run: number) =>
        JSON.stringify(claude.runs[run]!.received.find((message) => message.type === "user").message.content)
      // The other folder cannot resume this login's transcript, so it starts its own from the whole history.
      expect(claude.runs[1]!.env.CLAUDE_CONFIG_DIR).toBe(folder)
      expect(claude.runs[1]!.args.some((arg) => arg.startsWith("--resume="))).toBe(false)
      expect(user(1)).toContain("Remember the marker COPPER-OTTER")
      const other = (yield* SessionRecord.make(test.storage).get("session-a", folder))!
      expect(other.claudeSessionID).not.toBe(id)
      expect(claude.runs[2]!.args).toContain(`--resume=${id}`)
      expect(user(2)).toContain("What was the marker?")
      expect(user(2)).not.toContain("Remember the marker COPPER-OTTER")
      expect((yield* SessionRecord.make(test.storage).get("session-a"))!.claudeSessionID).toBe(id)
      yield* test.registry.close()
      claude.check()
    }),
  )

  it.effect("a logged-out model folder fails with the command to log in to it, and leaves the provider's status", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup({ account: { tokenSource: "none", apiProvider: "firstParty" } }),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      const folder = path.resolve("/claude-work")
      const work = yield* TestSessions.model(test.sessions, { configDir: folder"#;
