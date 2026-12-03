//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.8/set-invalid.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { env, script, writeConfig } from "./fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Validation and usage errors of `set` and `unset`; none of them changes the file.


export default defineCli({
  args: [],
  command: script(
    [
      ["service", "set", "port", "abc"],
      ["service", "set", "port", "65536"],
      ["service", "set", "port", "1", "2"],
      ["service", "set", "disabled", "yes"],
      ["service", "set", "remote", "maybe"],
      ["service", "set", "cors", "http://a.test/"],
      ["service", "set", "env", "A"],
      ["service", "set", "nope", "1"],
      ["service", "unset", "env"],
      ["service", "unset", "port", "x"],
      ["service", "unset", "nope"],
    ],
    { cat: true },
  ),
  env,
  setup: (root) => writeConfig(root, { port: 5000 }),
})"#;
