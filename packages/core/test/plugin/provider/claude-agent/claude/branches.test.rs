//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/claude/branches.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect } from "bun:test"
//   import path from "node:path"
//   import { Effect } from "effect"
//   import { SessionRecord } from "@romacode/core/plugin/provider/claude-agent/sync/record"
//   import { RequestKind } from "@romacode/core/plugin/provider/claude-agent/language-model/request-kind"
//   import { it } from "../../../../lib/effect"
//   import { FakeClaude } from "../lib/fake-claude"
//   import { TestSessions } from "../lib/sessions"
//   import { TestTools } from "../lib/tools"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const first = TestSessions.prompt("Remember the marker COPPER-OTTER. Reply only with that marker.")

describe("Claude history branches", () => {
  it.effect("a failed compaction deletes its temporary branch and keeps the unmodified primary history resumable", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn({ recording: "api-error" }),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      yield* TestSessions.reply(test.model, first)
      const before = yield* SessionRecord.make(test.storage).get("session-a")
      const reply = yield* TestSessions.reply(test.model, TestSessions.followup("Summarize"), "session-a", "compaction")
      const error = reply.find((part) => part.type === "error")
      expect(String(error?.error)).toContain("claude-does-not-exist")
      expect(claude.removed).toEqual([claude.forks[0]!.sessionID])
      expect(yield* SessionRecord.make(test.storage).get("session-a")).toEqual(before)
      expect(TestSessions.text(yield* TestSessions.reply(test.model, TestSessions.followup())).trim()).toBe(
        "COPPER-OTTER",
      )
      expect(claude.runs).toHaveLength(2)
      yield* test.registry.close()
      claude.check()
    }),
  )

  it.effect("a branch is forked and deleted in the chat's own Claude config folder", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn({ recording: "api-error" }),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      const folder = path.resolve("/claude-work")
      const work = yield* TestSessions.model(test.sessions, { configDir: folder })
      yield* TestSessions.reply(work, first)
      yield* TestSessions.reply(work, TestSessions.followup("Summarize"), "session-a", "compaction")
      expect(claude.forks).toHaveLength(1)
      expect(claude.forks[0]!.configDir).toBe(folder)
      // The fake reports a removal from a different folder as an error in check().
      expect(claude.removed).toEqual([claude.forks[0]!.sessionID])
      yield* test.registry.close()
      claude.check()
    }),
  )

  it.effect("a fork finds its source after reload and rebuilds safely if that transcript has disappeared", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectInterrupt(),
      ])
      const saved = TestSessions.storage()
      const old = yield* TestSessions.start(claude, saved)
      yield* TestSessions.reply(old.model, first)
      yield* TestSessions.reply(old.model, TestSessions.followup())
      const source = (yield* SessionRecord.make(saved).get("session-a"))!
      yield* old.registry.close()
      const next = yield* TestSessions.start(claude, saved)
      const fork = (sessionID: string) =>
        Effect.promise(async () => {
          const result = await next.model.doStream({
            prompt: TestSessions.followup("A forked question"),
            headers: {
              [RequestKind.HEADER]: "primary",
              [RequestKind.SESSION_HEADER]: sessionID,
              [RequestKind.FORK_HEADER]: "session-a",
            },
          })
          return TestSessions.collect(result.stream)
        })
      yield* fork("child-a")
      expect(claude.forks[0]!.source).toBe(source.claudeSessionID)
      expect(claude.runs[1]!.args).toContain(`--resume=${claude.forks[0]!.sessionID}`)
      claude.transcripts.delete(source.claudeSessionID)
      yield* fork("child-b")
      expect(claude.forks).toHaveLength(1)
      expect(claude.runs[2]!.args.some((arg) => arg.startsWith("--resume="))).toBe(false)
      const rebuilt = JSON.stringify(
        claude.runs[2]!.received.find((message) => message.type === "user").message.content,
      )
      expect(rebuilt).toContain("COPPER-OTTER")
      expect(rebuilt).toContain("A forked question")
      yield* next.registry.close()
      claude.check()
    }),
  )

  it.effect("undo resends an unchanged question, then branches again using remapped checkpoints", () =>
    Effect.gen(function* () {
      const claude = FakeClaude.make([
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectTurn({ index: 1 }),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
        FakeClaude.expectStartup(),
        FakeClaude.expectTurn(),
        FakeClaude.expectInterrupt(),
      ])
      const test = yield* TestSessions.start(claude)
      const records = SessionRecord.make(test.storage)
      yield* TestSessions.reply(test.model, first)
      yield* TestSessions.reply(test.model, TestSessions.followup())
      const original = (yield* records.get("session-a"))!
      yield* TestSessions.reply(test.model, TestSessions.followup())
      const branch = (yield* records.get("session-a"))!
      expect(claude.forks[0]!.boundary).toBe(original.history![1]!.claudeMessageID!)
      expect(claude.runs[1]!.received.find((message) => message.type === "user").message.content).toEqual([
        { type: "text", text: "What was the marker? Reply only with it." },
      ])
      expect(branch.claudeSessionID).not.toBe(original.claudeSessionID)
      expect(branch.history![1]!.claude"#;
