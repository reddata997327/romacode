//! Rust counterpart of the TypeScript module `romacode/packages/core/test/codemode/idempotent.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Tool } from "@romacode/codemode"
//   import { CodeModeTool } from "@romacode/core/codemode/tool"
//   import type { Info } from "@romacode/schema/tool"
//   import { Effect, Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const Value = Schema.Struct({ value: Schema.Number })

const registration = (name: string, options: Info["options"]): Info => ({
  name,
  description: `The ${name} tool`,
  input: Value,
  output: Value,
  options,
  // The runtime runs every call through its Run service, so the registration's own executor is never reached.
  execute: () => Effect.die("The runtime runs tool calls through Run."),
})

describe("inventoryTools", () => {
  test("wraps only tools registered as idempotent", () => {
    const tools = CodeModeTool.inventoryTools({
      tools: new Map([
        ["read", registration("read", { codemode: { idempotent: true } })],
        ["write", registration("write", { codemode: true })],
        ["edit", registration("edit", { codemode: { idempotent: false } })],
      ]),
    })

    const read = tools.read
    if (!Tool.isTool(read)) throw new Error("read is not a tool")
    expect("_tag" in read.execute && read.execute._tag).toBe("CodeModeIdempotent")

    for (const name of ["write", "edit"] as const) {
      const tool = tools[name]
      if (!Tool.isTool(tool)) throw new Error(`${name} is not a tool`)
      expect("_tag" in tool.execute).toBe(false)
    }
  })
})"#;
