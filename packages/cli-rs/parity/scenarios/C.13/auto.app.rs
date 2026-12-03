//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.13/auto.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"
//   import { catalog } from "./catalog"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// `--auto` (C01): the home prompt's metadata row says `auto` after the agent.


export default defineApp({
  args: { auto: true },
  routes: catalog,
  steps: [
    {
      checkpoint: "home",
      until: "Demo Model",
      masks: [HOME_PLACEHOLDER],
    },
  ],
})"#;
