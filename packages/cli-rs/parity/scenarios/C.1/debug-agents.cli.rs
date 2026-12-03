//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/debug-agents.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug agents`: the agents as the server sent them, unknown fields and key order kept, sorted by id.

export default defineCli({
  args: ["debug", "agents"],
  server: {
    routes: [
      {
        path: "/api/agent",
        json: {
          location: { directory: "/work" },
          data: [
            { id: "plan", name: "Plan", mode: "primary", extra: { nested: [1, 2.5, null, true] } },
            { id: "build", name: "Build", mode: "primary", unicode: "héllo ✓ \u0001" },
            { id: "Explore", name: "Explore", mode: "subagent", permission: [] },
            { id: "general", mode: "subagent", description: 'A "quoted" description' },
          ],
        },
      },
    ],
  },
})"#;
