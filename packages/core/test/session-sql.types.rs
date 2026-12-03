//! Rust counterpart of the TypeScript module `romacode/packages/core/test/session-sql.types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { SessionMessageTable } from "@romacode/core/session/sql"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type MessageData = (typeof SessionMessageTable.$inferInsert)["data"]

const user = {
  text: "Hello",
  time: { created: 0 },
} satisfies MessageData

const assistant = {
  agent: "build",
  model: { id: "model", providerID: "provider" },
  content: [],
  time: { created: 0 },
} satisfies MessageData

const invalid = {
  // @ts-expect-error Persisted message variants retain their field types.
  text: 42,
  time: { created: 0 },
} satisfies MessageData

void user
void assistant
void invalid"#;
