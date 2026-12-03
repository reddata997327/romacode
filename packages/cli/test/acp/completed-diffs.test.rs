//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/acp/completed-diffs.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import type { SessionUpdate } from "@agentclientprotocol/sdk"
//   import { Effect } from "effect"
//   import { tmpdir } from "../fixture/tmpdir"
//   import { ACPPermission } from "../../src/acp/permission"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("acp completed diffs", () => {
  test("leaves a script's changes alone: some have no diff, and a file can change more than once", async () => {
    await using tmp = await tmpdir()
    await Bun.write(`${tmp.path}/a.txt`, "a\nb\nc\n")
    const update = { sessionUpdate: "tool_call_update", toolCallId: "call_1", status: "completed" } as SessionUpdate
    const result = await Effect.runPromise(
      ACPPermission.withCompletedDiffs(
        update,
        {
          toolName: "execute",
          input: { code: "1" },
          metadata: {
            files: [
              { file: "a.txt", status: "modified", additions: 1, deletions: 0, patch: "@@ -1 +1,2 @@\n a\n+b\n" },
              { file: "a.txt", status: "modified", additions: 1, deletions: 0, patch: "@@ -1,2 +1,3 @@\n a\n b\n+c\n" },
            ],
          },
        },
        tmp.path,
      ),
    )
    expect(result).toBe(update)
  })
})"#;
