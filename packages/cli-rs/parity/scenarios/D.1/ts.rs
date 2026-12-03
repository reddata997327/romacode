//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/D.1/ts.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import path from "node:path"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const env_SOURCE: &str = r#"{
  ROMACODE_TS_BIN: path.join(import.meta.dir, "bin/romacode"),
  D1_CLI: cli,
  D1_PRELOAD: Bun.resolveSync("@opentui/solid/preload", cli),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The environment of the D.1 scenarios: `romacode-native` delegates to the TS CLI from source (`bin/romacode`),
// so both sides run the same TypeScript and must print the same thing. The TS side ignores these variables.

const cli = path.resolve(import.meta.dir, "../../../../cli")"#;
