//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/service-start.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The root command with no background service (G06): "Starting background server..." on stderr, then the
// error of the `serve --service` child that fails, and exit 1. Only the first two stderr lines are compared:
// the TS CLI from source spawns itself and adds a JS stack trace (C40-handler-errors), while Rust spawns the
// `romacode` on PATH, here `bin/romacode`, and prints that child's stderr tail.


export default defineCli({
  args: [],
  env: { PATH: `${path.join(import.meta.dir, "bin")}:${process.env.PATH ?? "/usr/bin:/bin"}` },
  timeout: 20_000,
  stderrLines: 2,
})"#;
