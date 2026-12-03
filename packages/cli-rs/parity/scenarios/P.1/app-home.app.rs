//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/P.1/app-home.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The app slot (P.1) on home: the test plugin's line shows under the route, below the home footer. TS loads the
// plugin from parity/plugins/app as a local plugin; Rust registers its twin when ROMACODE_PARITY_PLUGIN is `app`.

export default defineApp({
  config: { plugins: ["./plugins/app"] },
  env: { ROMACODE_PARITY_PLUGIN: "app" },
  steps: [
    {
      checkpoint: "home",
      until: "app plugin: app",
      masks: [HOME_PLACEHOLDER],
    },
  ],
})"#;
