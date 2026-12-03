//! Rust counterpart of the TypeScript module `romacode/packages/server/test/mcp-route.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"
//   import { Effect } from "effect"
//   import { tmpdirScoped } from "../../core/test/fixture/tmpdir"
//   import { it } from "../../core/test/lib/effect"
//   import { startServer } from "./fixture/server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"it.live("routes MCP server names longer than 100 characters to their handler (#53401)", () =>
  Effect.gen(function* () {
    const tmp = yield* tmpdirScoped("romacode-mcp-route-")
    const server = yield* startServer(tmp.path)
    const name = `t3-code-${"a".repeat(150)}`
    const url = new URL(`/api/experimental/mcp/${name}`, server.base)
    url.searchParams.set("location[directory]", tmp.path)

    const response = yield* Effect.promise(() => fetch(url, { method: "DELETE", headers: server.headers }))

    expect(response.status).toBe(404)
    expect(yield* Effect.promise(() => response.text())).toContain(name)
  }),
)"#;
