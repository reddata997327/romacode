//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/provider/claude-agent/claude/recorder.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { readdirSync, readFileSync } from "node:fs"
//   import path from "node:path"
//   import { Recorder } from "../lib/recorder"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("recording privacy", () => {
  test("checked-in recordings contain no thinking blocks or deltas", () => {
    const directory = path.join(import.meta.dir, "../fixtures/recordings")
    for (const name of readdirSync(directory)) {
      if (!name.endsWith(".jsonl")) continue
      const lines = readFileSync(path.join(directory, name), "utf8").trim().split("\n")
      for (const line of lines) {
        // Compare booleans so failures cannot print the offending content.
        const unchanged = JSON.stringify(Recorder.parse(line)) === JSON.stringify(JSON.parse(line))
        expect(unchanged, name).toBe(true)
      }
    }
  })
})"#;
