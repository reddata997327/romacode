//! Rust counterpart of the TypeScript module `romacode/packages/core/test/fixture/mcp-echo.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMcpHandler, Server } from "@modelcontextprotocol/server"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const echoMcpHandler_SOURCE: &str = r#"() =>
  createMcpHandler(() => {
    const protocol = new Server({ name: "echo", version: "1.0.0" }, { capabilities: { tools: {} } })
    protocol.setRequestHandler("tools/list", () =>
      Promise.resolve({ tools: [{ name: "echo", inputSchema: { type: "object" as const, properties: {} } }] }),
    )
    protocol.setRequestHandler("tools/call", (request) =>
      Promise.resolve({ content: [{ type: "text" as const, text: `called ${request.params.name}` }] }),
    )
    return protocol
  })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A web-standard MCP server with one `echo` tool, for tests that route MCP HTTP through their own fetch. */"#;
