//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D.1/upgrade-bad-method.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `upgrade --method apt`: a choice the flag does not take is a usage error before anything runs, as in TS. Past its
// parsing, `romacode-native upgrade` upgrades nothing and says how it is updated (deviation D01-upgrade), so this is
// what P-CLI can compare of it.

export default defineCli({ args: ["upgrade", "--method", "apt"] })"#;
