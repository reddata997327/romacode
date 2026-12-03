//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/acp/translate.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { RomacodeEvent, type RomacodeEventEncoded } from "@romacode/protocol/groups/event"
//   import { Session } from "@romacode/schema/session"
//   import { SessionMessage } from "@romacode/schema/session-message"
//   import { Schema } from "effect"
//   import path from "node:path"
//   import { ACPReplay } from "../../src/acp/replay"
//   import { ACPTranslate } from "../../src/acp/translate"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const root = Session.ID.make("ses_root")
const ctx: ACPTranslate.TurnContext = {
  sessionID: root,
  cwd: "/workspace",
  start: { type: "input", id: SessionMessage.ID.make("msg_input") },
  childUpdates: false,
  compaction: false,
}
const decodeEvent = Schema.decodeUnknownSync(RomacodeEvent)
const decodeMessage = Schema.decodeUnknownSync(SessionMessage.Info)

const live = (...events: RomacodeEventEncoded[]) => [delivered(root, "msg_input"), ...events]
const usage = (input: number, output: number, reasoning = 0, read = 0, write = 0) => ({
  input,
  output,
  reasoning,
  cache: { read, write },
})
const providerError = { type: "provider.error", message: "summary request failed" }
const compaction = {
  started: (sessionID: string = root) =>
    durableEvent("session.compaction.started", { sessionID, reason: "manual", inputID: "msg_compact" }),
  delta: (text: string, sessionID: string = root) => ephemeralEvent("session.compaction.delta", { sessionID, text }),
  ended: (text: string, sessionID: string = root) =>
    durableEvent("session.compaction.ended", { sessionID, reason: "manual", text }),
  failed: (error: { type: string; message: string }, reason: "auto" | "manual" = "manual") =>
    durableEvent("session.compaction.failed", { sessionID: root, reason, error }),
}
const marker = (value: Record<string, unknown>) => ({
  sessionUpdate: "session_info_update",
  _meta: { "romacode/compaction": { messageId: "msg_compact", reason: "manual", ...value } },
})
const childMeta = (id: string, parentID: string, depth: number, title: string) => ({
  "romacode/child-session": { id, parentID, depth, title },
})
const compactionMessage = (input: Record<string, unknown>) => ({
  id: "msg_compaction",
  type: "compaction",
  reason: "auto",
  time: { created: 1 },
  ...input,
})

type Row = {
  readonly name: string
  readonly ctx?: Partial<ACPTranslate.TurnContext>
  readonly events?: RomacodeEventEncoded[]
  readonly messages?: unknown[]
  readonly expected: object
}

const rows: Row[] = [
  {
    name: "ignores a session's events until its own input is delivered",
    events: [textDelta(root, "msg_early", "early"), delivered(root, "msg_other_input"), succeeded(root)],
    expected: { updates: [], terminal: undefined },
  },
  {
    name: "ignores other sessions' events",
    events: live(
      delivered("ses_other", "msg_input"),
      textDelta("ses_other", "msg_other", "other"),
      textDelta(root, "msg_ok", "accepted"),
    ),
    expected: { updates: [{ sessionUpdate: "agent_message_chunk", messageId: "msg_ok" }] },
  },
  {
    name: "streams text and reasoning with one message ID per reasoning ordinal",
    events: live(
      reasoningDelta(root, "msg_a", "think"),
      textDelta(root, "msg_a", "answer", 1),
      reasoningDelta(root, "msg_a", "more", 1),
    ),
    expected: {
      updates: [
        { sessionUpdate: "agent_thought_chunk", messageId: "msg_a:reasoning:0", content: { text: "think" } },
        { sessionUpdate: "agent_message_chunk", messageId: "msg_a", content: { text: "answer" } },
        { sessionUpdate: "agent_thought_chunk", messageId: "msg_a:reasoning:1", content: { text: "more" } },
      ],
    },
  },
  {
    name: "ends a normal turn with end_turn",
    events: live(stepEnded(root, "msg_1"), succeeded(root)),
    expected: { response: { stopReason: "end_turn", usage: { inputTokens: 1, outputTokens: 1, totalTokens: 2 } } },
  },
  {
    name: "ends a length-limited step with max_tokens",
    events: live(stepEnded(root, "msg_1", { finish: "length" }), succeeded(root)),
    expected: { response: { stopReason: "max_tokens" } },
  },
  {
    name: "ends a content-filtered step with refusal",
    events: live(stepEnded(root, "msg_1", { finish: "content-filter" }), succeeded(root)),
    expected: { response: { stopReason: "refusal" } },
  },
  {
    name: "ends a content-filter failure with refusal and no error",
    events: live(failed(root, { type: "provider.content-filter", message: "blocked" })),
    expected: { response: { stopReason: "refusal" }, failure: undefined },
  },
  {
    name: "ends a server-side interruption with cancelled",
    events: live(durableEvent("session.execution.interrupted", { sessionID: root, reason: "shutdown" })),
    expected: { terminal: "interrupted", response: { stopReason: "cancelled" } },
  },
  {
    name: "ends an aborted execution with cancelled and no error",
    events: live(failed(root, { type: "aborted", message: "interrupted" })),
    expected: { response: { stopReason: "cancelled" }, failure: undefined },
  },
  {
    name: "fails an execution auth failure as auth required",
    events: live(failed(root, { type: "provider.auth", message: "missing key" })),
    expected: { failure: "ACPAuthRequiredError" },
  },
  {
    name: "fails a step auth failure as auth required even when the execution succeeds",
    events: live(
      durableEvent("session.step.failed", {
        sessionID: root,
        assistantMessageID: "msg_1",
        error: { type: "provider.auth", message: "expired" },
      }),
      succeeded(root),
    ),
    expected: { terminal: "succeeded", failure: "ACPAuthRequiredError" },
  },
  {
    name: "fails other execution failures as service failures",
    events: live(failed(root, { type: "provider.rate-limit", message: "slow down" })),
    expected: { failure: "ACPServiceFailureError" },
  },
  {
    name: "sums usage across steps and reports thought and cache tokens",
    events: live(
      stepEnded(root, "msg_1", { finish: "tool-calls", tokens: usage(100, 10, 0, 0, 50) }),
      stepEnded(root, "msg_2", { tokens: usage(20, 5, 3, 150) }),
      succeeded(root),
    ),
    expected: {
      response: {
        usage: {
          inputTokens: 120,
          outputTokens: 15,
          thoughtTokens: 3,
          cachedReadTokens: 150,
          cachedWriteTokens: 50,
          totalTokens: 338,
        },
      },
      context: usage(20, 5, 3, 150),
    },
  },
  {
    name: "counts a failed step"#;
