//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.0b/reads.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The small reads of ABI 1.6 (P0b): the test plugin's line in the `app` slot shows its own width, the session tabs,
// the palette's keys, the model's variants and the pending keys, as each client answers them. TS loads the plugin from
// parity/plugins/p0b as a local plugin; Rust registers its twin when ROMACODE_PARITY_PLUGIN is `p0b`.

export default defineApp({
  config: { plugins: ["./plugins/p0b"] },
  env: { ROMACODE_PARITY_PLUGIN: "p0b" },
  steps: [
    {
      checkpoint: "home",
      until: "pending 0",
      masks: [HOME_PLACEHOLDER],
    },
  ],
})"#;
