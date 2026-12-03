//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/claude/accounts.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import type { SDKMessage } from "@anthropic-ai/claude-agent-sdk"
//   import os from "node:os"
//   import path from "node:path"
//   import { Effect, SubscriptionRef } from "effect"
//   import { ClaudeQueryOptions } from "@romacode/core/plugin/provider/claude-agent/claude/query-options"
//   import { RequestKind } from "@romacode/core/plugin/provider/claude-agent/language-model/request-kind"
//   import { it } from "../../../../lib/effect"
//   import { FakeClaude } from "../lib/fake-claude"
//   import { TestSessions } from "../lib/sessions"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const first = TestSessions.prompt("Remember the marker COPPER-OTTER. Reply only with that marker.")
// configDir is resolved to the platform's path form, so the tests name their folders the same way.
const a = path.resolve("/accounts/a")
const b = path.resolve("/accounts/b")
const c = path.resolve("/accounts/c")
const pool = { configDir: [a, b, c] }
const resetsAt = 1792800000

// A recorded failed turn, rewritten into the messages Claude Code sends when a subscription limit refuses it.
function limitTurn() {
  const turn = FakeClaude.expectTurn({ recording: "api-error" })
  const replies: SDKMessage[] = []
  for (const message of turn.replies as SDKMessage[]) {
    if (message.type === "assistant" && message.error) {
      replies.push({
        type: "rate_limit_event",
        uuid: crypto.randomUUID(),
        session_id: message.session_id,
        rate_limit_info: { status: "rejected", rateLimitType: "seven_day", resetsAt },
      })
      replies.push({ ...message, error: "rate_limit" as const })
      continue
    }
    if (message.type === "result" && message.subtype === "success") {
      const result = "You've hit your weekly limit · resets Mon 12:00am"
      replies.push({ ...message, is_error: true, result, api_error_status: 429 })
      continue
    }
    replies.push(message)
  }
  return { ...turn, replies }
}

// A normal reply whose turn still ends at a limit, after the text was shown.
function limitAfterText() {
  const turn = FakeClaude.expectTurn()
  const replies: SDKMessage[] = []
  for (const message of turn.replies as SDKMessage[]) {
    if (message.type === "result" && message.subtype === "success") {
      const reply = replies.findLast((item) => item.type === "assistant")!
      replies.push({ ...reply, error: "rate_limit" as const, message: { ...reply.message, content: [] } })
      replies.push({ ...message, is_error: true, result: "You've hit your limit", api_error_status: 429 })
      continue
    }
    replies.push(message)
  }
  return { ...turn, replies }
}

describe("Claude accounts", () => {
  test("configDir takes one folder or a list, expanding ~, and the login check uses the first", () => {
    const home = path.join(os.homedir(), ".claude-1")
    expect(ClaudeQueryOptions.configDirs("~/.claude-1")).toEqual([home])
    expect(ClaudeQueryOptions.configDirs(["~/.claude-1", "/tmp/claude-2"])).toEqual([
      home,
      path.resolve("/tmp/claude-2"),
    ])
    expect(ClaudeQueryOptions.configDirs(undefined)).toEqual([])
    const env = ClaudeQueryOptions.connectionEnv({ settings: { configDir: ["~/.claude-1", "/tmp/claude-2"] } })
    expect(env).toEqual({ CLAUDE_CONFIG_DIR: home })
  })

  it.effect("a refused chat retries unseen on the next account and stays there", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        limitTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude, TestSessions.storage(), pool)
      const one = yield* TestSessions.reply(test.model, first)
      expect(TestSessions.text(one)).toBe("COPPER-OTTER")
      expect(one.some((part) => part.type === "error")).toBe(false)
      const two = yield* TestSessions.reply(test.model, TestSessions.followup())
      expect(TestSessions.text(two)).toBe("COPPER-OTTER")
      expect(claude.runs.map((run) => run.env.CLAUDE_CONFIG_DIR)).toEqual([a, b])
      expect(test.storage.data.get("accounts/session-a")).toBe(b)
      const status = yield* SubscriptionRef.get(test.input.status.state)
      expect(status.type === "ready" && status.configDir).toBe(b)
      yield* test.registry.close()
      claude.check()
    }),
  )

  it.effect("a new chat starts on the account that last worked", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        limitTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
      ])
      const saved = TestSessions.storage()
      const old = yield* TestSessions.start(claude, saved, pool)
      yield* TestSessions.reply(old.model, first)
      expect(saved.data.get("last-account")).toBe(b)
      // After a restart, a new chat skips the refused account.
      yield* old.registry.close()
      const test = yield* TestSessions.start(claude, saved, pool)
      const parts = yield* TestSessions.reply(test.model, first, "session-b")
      expect(TestSessions.text(parts)).toBe("COPPER-OTTER")
      expect(claude.runs.map((run) => run.env.CLAUDE_CONFIG_DIR)).toEqual([a, b, b])
      expect(saved.data.get("accounts/session-b")).toBe(b)
      yield* test.registry.close()
      claude.check()
    }),
  )

  it.effect("a side call starts on its chat's account and can rotate without moving the chat", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectStartup(),
        limitTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude, TestSessions.storage(), pool)
      yield* TestSessions.reply(test.model, first)
      const summary = yield* TestSessions.reply(
        test.model,
        TestSessions.followup("Summarize"),
        "session-a",
        "compaction",
      )
      expect(summary.some((part) => part.type === "error")).toBe(false)
      expect(claude.forks.map((fork) => fork.configDir)).toEqual([a])
      expect(claude.runs.map((run) ="#;
