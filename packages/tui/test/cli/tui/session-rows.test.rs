//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/cli/tui/session-rows.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import type { SessionMessageAssistant, SessionMessageInfo } from "@romacode/client"
//   import { createMemo, createRoot } from "solid-js"
//   import { createStore } from "solid-js/store"
//   import { SessionTurn } from "@romacode/util/session-turn"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const reduceSessionRows = (messages: SessionMessageInfo[], inputs = new Set<string>(), turnTokens = false) =>
  reduceRows(messages, inputs, turnTokens, "medium")

test("indexed tail footer calculations do not subscribe to an unrelated history prefix", () => {
  createRoot((dispose) => {
    try {
      const final = assistant("final", [])
      final.time = { created: 2_000, streamed: 3_000, completed: 5_000 }
      final.tokens = { input: 1, output: 20, reasoning: 0, cache: { read: 0, write: 0 } }
      const [messages, setMessages] = createStore<SessionMessageInfo[]>([
        { type: "user", id: "old-input", text: "Old question", time: { created: 0 } },
        assistant("old-step", []),
        { type: "user", id: "input", text: "Current question", time: { created: 1_000 } },
        final,
      ])
      let runs = 0
      const footer = createMemo(() => {
        runs++
        const current = messages[3]
        if (current.type !== "assistant") throw new Error("Expected an assistant")
        return [
          SessionTurn.duration(messages, current, { index: 3 }),
          SessionTurn.tokensPerSecond(messages, current, { index: 3 }),
        ]
      })
      expect(footer()).toEqual([4_000, 20])
      setMessages(0, { type: "user", id: "replaced-prefix", text: "Older question", time: { created: 50 } })
      expect(footer()).toEqual([4_000, 20])
      expect(runs).toBe(1)

      setMessages(2, "time", "created", 1_500)
      expect(footer()).toEqual([3_500, 20])
      setMessages(3, { ...final, time: { ...final.time, streamed: 4_000 }, tokens: { ...final.tokens, output: 60 } })
      expect(footer()).toEqual([3_500, 30])
      expect(runs).toBe(3)
    } finally {
      dispose()
    }
  })
})

test("filters OpenAI cache quantization from cache reuse drops", () => {
  const openai = { id: "gpt", providerID: "openai" }
  expect(cacheReuseDrop(undefined, { read: 10_000, model: openai })).toBeUndefined()
  expect(cacheReuseDrop({ read: 10_000, model: openai }, { read: 11_000, model: openai })).toBeUndefined()
  expect(cacheReuseDrop({ read: 10_000, model: openai }, { read: 8_977, model: openai })).toBe(1_023)
  expect(cacheReuseDrop({ read: 10_000, model: openai }, { read: 8_976, model: openai })).toBeUndefined()
  expect(cacheReuseDrop({ read: 10_000, model: openai }, { read: 8_500, model: openai })).toBeUndefined()
  expect(cacheReuseDrop({ read: 10_000, model: openai }, { read: 7_952, model: openai })).toBeUndefined()
  expect(cacheReuseDrop({ read: 10_000, model: openai }, { read: 7_951, model: openai })).toBe(2_049)
})

test("compares cache reuse only for the same model", () => {
  const previous = { read: 10_000, model: { id: "claude", providerID: "anthropic" } }
  expect(cacheReuseDrop(previous, { read: 8_976, model: { id: "gpt", providerID: "openai" } })).toBeUndefined()
  expect(cacheReuseDrop(previous, { read: 8_976, model: { id: "claude", providerID: "anthropic" } })).toBe(1_024)
  expect(
    cacheReuseDrop(
      { read: 10_000, model: { id: "gpt", providerID: "openai", variant: "low" } },
      { read: 8_976, model: { id: "gpt", providerID: "openai", variant: "high" } },
    ),
  ).toBeUndefined()
})

test("carries model identity with the cross-turn cache baseline", () => {
  const first = assistant("assistant-1", [])
  first.model = { id: "claude", providerID: "anthropic" }
  first.finish = "stop"
  first.tokens = { input: 1, output: 0, reasoning: 0, cache: { read: 10_000, write: 0 } }
  const second = assistant("assistant-2", [])
  second.model = { id: "gpt", providerID: "openai" }
  second.finish = "stop"
  second.tokens = { input: 1, output: 0, reasoning: 0, cache: { read: 8_976, write: 0 } }

  const rows = reduceSessionRows(
    [
      { type: "user", id: "user-1", text: "First", time: { created: 0 } },
      first,
      { type: "user", id: "user-2", text: "Second", time: { created: 2 } },
      second,
    ],
    new Set(),
    true,
  ).filter((row) => row.type === "turn-usage")

  expect(rows).toEqual([
    { type: "turn-usage", messageIDs: ["assistant-1"] },
    {
      type: "turn-usage",
      messageIDs: ["assistant-2"],
      previousCache: { read: 10_000, model: { id: "claude", providerID: "anthropic" } },
    },
  ])
})

test("resets the cross-turn cache baseline after compaction", () => {
  const first = assistant("assistant-1", [])
  first.finish = "stop"
  first.tokens = { input: 1, output: 0, reasoning: 0, cache: { read: 370_176, write: 0 } }
  const second = assistant("assistant-2", [])
  second.finish = "stop"
  second.tokens = { input: 1, output: 0, reasoning: 0, cache: { read: 13_824, write: 0 } }

  const rows = reduceSessionRows(
    [
      first,
      {
        type: "compaction",
        id: "compaction-1",
        status: "completed",
        reason: "auto",
        summary: "Compacted context",
        time: { created: 2 },
      },
      second,
    ],
    new Set(),
    true,
  ).filter((row) => row.type === "turn-usage")

  expect(rows).toEqual([
    { type: "turn-usage", messageIDs: ["assistant-1"] },
    { type: "turn-usage", messageIDs: ["assistant-2"] },
  ])
})

test("closes turn usage on the idle marker so steered steps share one footer", () => {
  const step = (id: string, read: number) => ({
    ...assistant(id, []),
    finish: "stop" as const,
    tokens: { input: 1, output: 0, reasoning: 0, cache: { read, write: 0 } },
  })
  const idle = (id: string, created: number): SessionMessageInfo => ({
    type: "idle",
    id,
    outcome: "succeeded",
    time: { created },
  })
  const messages: SessionMessageInfo[] = [
    { type: "user", id: "user-1", text: "First", time: { created: 0 } },
    step("assistant-1", 1_000),
    { type: "user", id: "steer", text: "Also this", time: { created: 2 } },
    step("assistant-2", 2_000),
    idle("idle-1", 3),
    { type: "user", id: "user-2", text: "Second", time: { created: 4 } },
    step("assistant-3", 3_000),
    { type: "user", id: "steer-2", text: "Wait", time: { created: 5 } }"#;
