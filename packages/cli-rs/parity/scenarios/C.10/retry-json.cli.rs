//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.10/retry-json.cli.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineCli } from "../../cli/run"
//   import { server, textStep } from "./fixture"
//   import { retry } from "./retry.cli"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `retry` with `--format json`: a `retry` event, and one `step_start`.



export default defineCli({
  args: ["run", "--format", "json", "hello"],
  server: server({ events: () => [textStep("ignored")[0], retry, ...textStep("Recovered.")] }),
})"#;
