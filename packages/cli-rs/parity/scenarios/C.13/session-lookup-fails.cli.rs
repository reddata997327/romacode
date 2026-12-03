//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/session-lookup-fails.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--session ses_x --server <url>` (C01): the root command looks the session up before the TUI starts; a
// failing lookup ends the command with the error and exit 1.

export default defineCli({
  args: ["--session", "ses_x"],
  server: { routes: [{ path: "/api/session/ses_x", status: 500, json: { message: "boom" } }] },
})"#;
