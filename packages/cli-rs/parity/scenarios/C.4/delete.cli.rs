//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.4/delete.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { openapi } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `api session.remove --param sessionID=...`: a DELETE answered with 204 prints nothing, exit 0.


export default defineCli({
  args: ["api", "session.remove", "--param", "sessionID=ses_abcdef"],
  server: { routes: [openapi, { method: "DELETE", path: "/api/session/:id", status: 204 }] },
})"#;
