//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/entry.body.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import os from "os"
//   import path from "path"
//   import type { SessionMessageAssistantTool } from "@romacode/client/promise"
//   import { entryBody, entryCanStream, entryDone } from "../../src/mini/entry.body"
//   import type { StreamCommit, ToolSnapshot } from "../../src/mini/types"
//   import { canonicalToolPart } from "./fixture/tool-part"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function commit(input: Partial<StreamCommit> & Pick<StreamCommit, "kind" | "text" | "phase" | "source">): StreamCommit {
  return input
}

function toolCommit(input: {
  tool: string
  state: SessionMessageAssistantTool["state"]
  directory?: string
  phase?: StreamCommit["phase"]
  toolState?: StreamCommit["toolState"]
  text?: string
  id?: string
  messageID?: string
}) {
  return commit({
    kind: "tool",
    text: input.text ?? "",
    phase: input.phase ?? "final",
    source: "tool",
    tool: input.tool,
    directory: input.directory,
    toolState:
      input.toolState ??
      (input.state.status === "error" ? "error" : input.state.status === "completed" ? "completed" : "running"),
    messageID: input.messageID,
    part: canonicalToolPart(input.tool, input.state, input.id),
  })
}

function structured(next: StreamCommit) {
  const body = entryBody(next)
  expect(body.type).toBe("structured")
  if (body.type !== "structured") {
    throw new Error("expected structured body")
  }

  return body.snapshot
}

describe("run entry body", () => {
  test("renders a failed direct shell as an error instead of completed success", () => {
    const failed = commit({
      kind: "tool",
      text: "Shell exited with code 7",
      phase: "final",
      source: "tool",
      tool: "shell",
      toolState: "error",
      toolError: "Shell → exited · code 7",
      shell: { command: "false" },
    })
    expect(entryBody(failed)).toEqual({ type: "text", content: "✖ shell failed: Shell → exited · code 7" })
    expect(entryBody(failed, { mono: true })).toEqual({
      type: "text",
      content: "! shell failed: Shell → exited · code 7",
    })
  })

  test("renders assistant, reasoning, and user entries in their display formats", () => {
    expect(
      entryBody(
        commit({
          kind: "assistant",
          text: "# Title\n\nHello **world**",
          phase: "progress",
          source: "assistant",
          partID: "part-1",
        }),
      ),
    ).toEqual({
      type: "markdown",
      content: "# Title\n\nHello **world**",
    })

    const thought = commit({
      kind: "reasoning",
      text: "Thinking: plan next steps",
      phase: "progress",
      source: "reasoning",
      partID: "reason-1",
    })
    const reasoning = entryBody(thought)
    // Reasoning follows session.markdown: native Markdown when rendered (the default), highlighted source otherwise.
    for (const [options, body] of [
      [undefined, { type: "markdown", content: "_Thinking:_ plan next steps" }],
      [{ markdown: "rendered" }, { type: "markdown", content: "_Thinking:_ plan next steps" }],
      [{ markdown: "source" }, { type: "code", filetype: "markdown", content: "_Thinking:_ plan next steps" }],
      [
        { markdown: "rendered", mono: true },
        { type: "text", content: "Thinking: plan next steps" },
      ],
    ] as const)
      expect(entryBody(thought, options)).toEqual(body)
    expect(
      entryCanStream(
        commit({
          kind: "reasoning",
          text: "Thinking: plan next steps",
          phase: "progress",
          source: "reasoning",
        }),
        reasoning,
      ),
    ).toBe(true)

    expect(
      entryBody(
        commit({
          kind: "user",
          text: "Inspect footer tabs",
          phase: "start",
          source: "system",
        }),
      ),
    ).toEqual({
      type: "text",
      content: "› Inspect footer tabs",
    })
    expect(
      entryBody(commit({ kind: "user", text: "Inspect footer tabs", phase: "start", source: "system" }), {
        mono: true,
      }),
    ).toEqual({ type: "text", content: "> Inspect footer tabs" })
  })

  for (const item of [
    {
      name: "keeps completed write tool finals structured",
      commit: toolCommit({
        tool: "write",
        state: {
          status: "completed",
          input: {
            path: "src/a.ts",
            content: "const x = 1\n",
          },
          metadata: {},
          content: [{ type: "text", text: "" }],
        },
      }),
      snapshot: {
        kind: "code",
        title: "# Wrote src/a.ts",
        content: "const x = 1\n",
        file: "src/a.ts",
      },
    },
    {
      name: "keeps completed edit tool finals structured",
      commit: toolCommit({
        tool: "edit",
        state: {
          status: "completed",
          input: {
            path: "src/a.ts",
          },
          metadata: {
            files: [{ file: "src/a.ts", status: "modified", patch: "@@ -1 +1 @@\n-old\n+new\n" }],
          },
          content: [{ type: "text", text: "" }],
        },
      }),
      snapshot: {
        kind: "diff",
        items: [
          {
            title: "# Edited src/a.ts",
            diff: "@@ -1 +1 @@\n-old\n+new\n",
            file: "src/a.ts",
          },
        ],
      },
    },
    {
      name: "keeps completed patch tool finals structured",
      commit: toolCommit({
        tool: "patch",
        state: {
          status: "completed",
          input: {},
          content: [{ type: "text", text: "" }],
          metadata: {
            files: [
              {
                status: "modified",
                file: "src/a.ts",
                patch: "@@ -1 +1 @@\n-old\n+new\n",
              },
            ],
          },
        },
      }),
      snapshot: {
        kind: "diff",
        items: [
          {
            title: "# Patched src/a.ts",
            diff: "@@ -1 +1 @@\n-old\n+new\n",
            file: "src/a.ts",
            deletions: 0,
          },
        ],
      },
    },
  ] satisfies Array<{ name: string; commit: StreamCommit; snapshot: ToolSnapshot }>) {
    test(item.name, () => {
      expect(structured(item.commit)).toEqual(item.snapshot)
    })
  }

  test("keeps running subagent tool state out of scrollback", () => {
    expect(
      entryBody(
        toolCommit({
          tool: "subagent",
          phase: "start",
          toolState: "running",
"#;
