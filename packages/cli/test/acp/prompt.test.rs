//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/acp/prompt.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import type { SessionNotification } from "@agentclientprotocol/sdk"
//   import type { RomacodeEventEncoded } from "@romacode/protocol/groups/event"
//   import { Schema } from "effect"
//   import { mkdir } from "node:fs/promises"
//   import path from "node:path"
//   import { pathToFileURL } from "node:url"
//   import { createTwoFilesPatch } from "diff"
//   import { tmpdir } from "../fixture/tmpdir"
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const lost = { type: "provider.transport", message: "stream connection lost" }

// A "hold" prompt is admitted, streams, and fails a step, then waits on its retry until interrupted.
const held = {
  onPrompt: ({ sessionID, id, text }) =>
    text === "hold"
      ? [
          delivered(sessionID, id),
          textDelta(sessionID, "msg_held", "working"),
          durableEvent("session.step.failed", { sessionID, assistantMessageID: "msg_held", error: lost }),
          durableEvent("session.retry.scheduled", {
            sessionID,
            assistantMessageID: "msg_held",
            attempt: 1,
            at: 0,
            error: lost,
          }),
        ]
      : turn(sessionID, id),
  onInterrupt: ({ sessionID }) => [interrupted(sessionID)],
} satisfies WireOptions

describe("acp prompt turns over the wire", () => {
  test("streams an admitted turn and resolves with usage after its terminal event", async () => {
    const releaseAdmission = Promise.withResolvers<void>()
    await using acp = await startSession({ onPrompt: () => releaseAdmission.promise })
    await acp.request("session/set_config_option", {
      sessionId: acp.sessionId,
      configId: "model",
      value: "test/second-model",
    })
    acp.server.sessions.set(acp.sessionId, makeSession(acp.sessionId, { cost: 3.5 }))

    const prompt = acp.prompt(acp.sessionId, "hi")
    const settled = { value: false }
    void prompt.finally(() => {
      settled.value = true
    })
    const submitted = await acp.until(() => acp.server.prompts[0], "prompt submission")
    const sessionID = acp.sessionId
    acp.server.send(
      ...turn(
        sessionID,
        submitted.id,
        reasoningDelta(sessionID, "msg_assistant", "think-1"),
        reasoningDelta(sessionID, "msg_assistant", " continued"),
        textDelta(sessionID, "msg_assistant", "hello", 1),
        reasoningDelta(sessionID, "msg_assistant", "think-2", 1),
        toolStarted(sessionID, "call_ok", "shell"),
        toolCalled(sessionID, "call_ok", { command: "printf done", workdir: "sub" }),
        toolProgress(sessionID, "call_ok", { phase: 1 }),
        toolSucceeded(sessionID, "call_ok", { exit: 0 }, "done"),
        toolStarted(sessionID, "call_fail", "read"),
        toolCalled(sessionID, "call_fail", { path: "/workspace/missing.ts" }),
        toolFailed(sessionID, "call_fail", { error: { type: "tool.error", message: "not found" } }),
        stepEnded(sessionID, "msg_assistant", {
          tokens: { input: 100, output: 40, reasoning: 7, cache: { read: 11, write: 13 } },
        }),
      ),
    )
    await acp.until(() => turnUpdates(acp.updates).length === 11, "streamed updates")
    expect(settled.value).toBe(false)
    releaseAdmission.resolve()

    expect(await prompt).toEqual({
      stopReason: "end_turn",
      usage: {
        inputTokens: 100,
        outputTokens: 40,
        thoughtTokens: 7,
        cachedReadTokens: 11,
        cachedWriteTokens: 13,
        totalTokens: 171,
      },
      _meta: {},
    })
    expect(acp.server.submissions).toEqual([
      { kind: "prompt", sessionID, id: expect.stringMatching(/^msg_/), text: "hi", files: [], delivery: "steer" },
    ])
    expect(
      turnUpdates(acp.updates).map((item) => [
        item.update.sessionUpdate,
        "toolCallId" in item.update
          ? item.update.toolCallId
          : "messageId" in item.update
            ? item.update.messageId
            : undefined,
        "status" in item.update ? item.update.status : undefined,
      ]),
    ).toEqual([
      ["agent_thought_chunk", "msg_assistant:reasoning:0", undefined],
      ["agent_thought_chunk", "msg_assistant:reasoning:0", undefined],
      ["agent_message_chunk", "msg_assistant", undefined],
      ["agent_thought_chunk", "msg_assistant:reasoning:1", undefined],
      ["tool_call", "call_ok", "pending"],
      ["tool_call_update", "call_ok", "in_progress"],
      ["tool_call_update", "call_ok", "in_progress"],
      ["tool_call_update", "call_ok", "completed"],
      ["tool_call", "call_fail", "pending"],
      ["tool_call_update", "call_fail", "in_progress"],
      ["tool_call_update", "call_fail", "failed"],
    ])
    expect(turnUpdates(acp.updates)[2]?.update).toEqual({
      sessionUpdate: "agent_message_chunk",
      messageId: "msg_assistant",
      content: { type: "text", text: "hello" },
    })
    expect(turnUpdates(acp.updates)[5]?.update).toMatchObject({
      title: "printf done",
      kind: "execute",
      locations: [{ path: path.resolve("/workspace", "sub") }],
      rawInput: { command: "printf done", workdir: "sub" },
    })
    expect(turnUpdates(acp.updates)[7]?.update).toMatchObject({
      content: [{ type: "content", content: { type: "text", text: "done" } }],
      rawOutput: { metadata: { exit: 0 } },
    })
    expect(turnUpdates(acp.updates)[10]?.update).toMatchObject({
      content: [{ type: "content", content: { type: "text", text: "not found" } }],
      rawOutput: { error: "not found" },
    })
    expect(await acp.waitForUpdate((item) => item.update.sessionUpdate === "usage_update")).toEqual({
      sessionId: sessionID,
      update: { sessionUpdate: "usage_update", used: 171, size: 200_000, cost: { amount: 3.5, currency: "USD" } },
    })
  })

  test("reports full-file diffs for a completed edit and patch", async () => {
    await using dir = await tmpdir()
    const file = (name: string) => path.resolve(dir.path, name)
    const edited = "one\r\nthree\r\n"
    const indented = "  const x = 1\n  const y = 3\n"
    const formatted = "keep\nnew\n// formatted\n"
    const added = "two\n"
    await Promise.all([
      Bun.write(file("edited.ts"), edited),
      Bun.write(file("indented.ts"), indented),
      Bun.write(file("formatted.ts"), formatted),
      Bun.write(file("added.ts"), added),
    ])
    const patch = [
      "*** Begin Patch",
      "*** Update File: indented.ts",
      "@@",
      "   const x = 1",
      "-  const y = 2",
      "+  const y = 3"#;
