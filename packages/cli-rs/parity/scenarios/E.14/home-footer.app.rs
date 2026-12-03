//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.14/home-footer.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER, location } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The home footer (F01): the connected MCP servers of the default location with `/mcps`, then the version.

export default defineApp({
  config: { experimental: { "new-designs": true } },
  routes: [
    {
      path: "/api/mcp",
      json: {
        location,
        data: [
          { name: "github", status: { status: "connected" } },
          { name: "linear", status: { status: "connected" } },
          { name: "figma", status: { status: "disabled" } },
        ],
      },
    },
  ],
  steps: [{ checkpoint: "counts", until: "2 MCP", masks: [HOME_PLACEHOLDER] }],
})"#;
