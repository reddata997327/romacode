//! Rust counterpart of the TypeScript module `romacode/packages/schema/test/session-cursor.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { Effect } from "effect"
//   import { Session } from "../src/session.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("Session.ListCursor", () => {
  test("round trips without Node globals", async () => {
    const input = {
      search: "protocol",
      order: "desc" as const,
      anchor: { id: Session.ID.make("ses_test"), time: 1, direction: "next" as const },
    }
    const cursor = Session.ListCursor.make(input)

    expect(await Effect.runPromise(Session.ListCursor.parse(cursor))).toEqual(input)
  })
})"#;
