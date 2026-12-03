//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.1/cold.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A cold Location (AGENTS.md "Plugin Loading"): the catalogs answer before the plugins load, so agents, models,
// providers, and commands are empty. The home shows no agent or model line, and the model picker opens empty.

const empty = { json: { location: { directory: "/tmp/romacode/packages/tui" }, data: [] } }
// The home prompt's placeholder row: its example is random.
const prompt = [HOME_PLACEHOLDER]

export default defineApp({
  routes: ["/api/agent", "/api/model", "/api/provider", "/api/command"].map((path) => ({ path, ...empty })),
  steps: [
    { checkpoint: "home", until: "Ask anything", masks: prompt },
    { keys: ["ctrl+x", "m"] },
    { checkpoint: "models", until: "Free models" },
  ],
})"#;
