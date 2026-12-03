//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.1/debug-paths.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `debug paths`: every global path from the sandbox's XDG roots. The database name depends on the
// channel, which TS embeds at build time (`local` from source) and Rust reads at run time; turning
// channel databases off makes both `romacode.db` (deviation C09-db-channel).

export default defineCli({
  args: ["debug", "paths"],
  env: { ROMACODE_DISABLE_CHANNEL_DB: "1" },
})"#;
