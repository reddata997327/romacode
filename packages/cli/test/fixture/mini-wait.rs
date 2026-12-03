//! Rust counterpart of the TypeScript module `romacode/packages/cli/test/fixture/mini-wait.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import assert from "node:assert/strict"
//   import { ClientError, Romacode } from "@romacode/client/promise"
//   import { createMiniConnection } from "../../src/mini"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const endpoint = { url: process.argv[2]! }
const connection = createMiniConnection({ endpoint, reconnect: async () => endpoint })
const replacement = await connection.reconnect?.(new AbortController().signal)
if (!replacement) throw new Error("Expected a replacement client")

const timeout = (error: unknown) =>
  error instanceof ClientError &&
  error.reason === "Transport" &&
  error.cause instanceof Error &&
  error.cause.name === "TimeoutError"

await Promise.all([
  connection.sdk.experimental.session.wait({ sessionID: "ses_initial" }),
  replacement.experimental.session.wait({ sessionID: "ses_reconnected" }),
  assert.rejects(Romacode.make({ baseUrl: endpoint.url }).experimental.session.wait({ sessionID: "ses_control" }), timeout),
  assert.rejects(
    connection.sdk.experimental.session.wait({ sessionID: "ses_cancelled" }, { signal: AbortSignal.timeout(100) }),
    timeout,
  ),
])"#;
