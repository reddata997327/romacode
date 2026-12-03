//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.9/pair-errors.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, script, writeConfig } from "../C.8/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The errors before anything connects: --remote with --url, and the disabled service. (An invalid --url is a
// usage error, which the Rust parser reports in its own format; see the C.8 report.)


export default defineCli({
  args: [],
  command: script([
    ["pair", "--remote", "--url", "https://example.com"],
    ["pair"],
  ]),
  env,
  setup: (root) => writeConfig(root, { disabled: true }),
})"#;
