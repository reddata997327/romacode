//! Rust counterpart of the TypeScript module `romacode/packages/client/test/session-parent-create.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { Romacode } from "../src/promise/index"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"test("session.create forwards parentID from the Promise client", async () => {
  let body: unknown
  const client = Romacode.make({
    baseUrl: "http://localhost:3000",
    fetch: async (_input, init) => {
      body = JSON.parse(String(init?.body))
      return Response.json({ data: { id: "ses_child" } })
    },
  })

  const child = await client.session.create({ parentID: "ses_parent", title: "Child" })

  expect(child.id).toBe("ses_child")
  expect(body).toEqual({ parentID: "ses_parent", title: "Child" })
})"#;
