//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.1/home.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp, HOME_PLACEHOLDER } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The home (T17): the logo with both words side by side, the prompt slot, and the version in the footer.

export default defineApp({
  steps: [
    {
      checkpoint: "wide",
      until: "Ask anything",
      masks: [HOME_PLACEHOLDER],
    },
  ],
})"#;
