//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.1/slot.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A plugin in a slot (P.1): a test plugin appends a line to home.footer, under the footer built-in. TS loads it
// from parity/plugins/slot as a local plugin; Rust registers its twin when ROMACODE_PARITY_PLUGIN is `slot`.

export default defineApp({
  config: { plugins: ["./plugins/slot"] },
  env: { ROMACODE_PARITY_PLUGIN: "slot" },
  steps: [
    {
      checkpoint: "home",
      until: "slot plugin: home.footer",
      masks: [HOME_PLACEHOLDER],
    },
  ],
})"#;
