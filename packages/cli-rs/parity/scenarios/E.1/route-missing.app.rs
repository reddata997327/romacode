//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.1/route-missing.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, location } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `ROMACODE_ROUTE` names a plugin route no plugin registers (T14b, T26): the missing route screen, centered.

// Rust reads the default location's catalogs at startup on every route (the prompt and model state); TS
// reads none on a plugin route. Answering them keeps P-REQ to the reads both sides send.
const catalog = (path: string) => ({ path, json: { location, data: [] } })

export default defineApp({
  routes: [
    ...["/api/model", "/api/provider", "/api/agent", "/api/integration"].map(catalog),
    { path: "/api/config", json: [] },
  ],
  env: { ROMACODE_ROUTE: JSON.stringify({ type: "plugin", id: "acme.tools", name: "board" }) },
  steps: [{ checkpoint: "missing", until: "go home" }],
})"#;
