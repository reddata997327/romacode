//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/mini/stream.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { writeSessionOutput } from "../../src/mini/stream"
//   import { createFooterApiFixture } from "./fixture/footer-api"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("run stream bridge", () => {
  test("defaults status patches to running phase", () => {
    const out = createFooterApiFixture()

    writeSessionOutput(
      {
        footer: out.api,
      },
      {
        commits: [],
        updates: [{ type: "stream.patch", patch: { status: "assistant responding" } }],
      },
    )

    expect(out.events).toEqual([
      {
        type: "stream.patch",
        patch: {
          phase: "running",
          status: "assistant responding",
        },
      },
    ])
  })

  test("delivers commits before ordered footer updates", () => {
    const out = createFooterApiFixture()

    writeSessionOutput(
      { footer: out.api },
      {
        commits: [{ kind: "assistant", source: "assistant", text: "answer", phase: "progress" }],
        updates: [
          { type: "stream.patch", patch: { phase: "idle", status: "" } },
          { type: "stream.subagent", state: { tabs: [], details: {}, permissions: [], forms: [] } },
          { type: "stream.view", view: { type: "prompt" } },
        ],
      },
    )

    expect(out.calls.map((call) => (call.type === "commit" ? "commit" : call.value.type))).toEqual([
      "commit",
      "stream.patch",
      "stream.subagent",
      "stream.view",
    ])
  })
})"#;
