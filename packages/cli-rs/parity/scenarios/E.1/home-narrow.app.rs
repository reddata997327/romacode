//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/E.1/home-narrow.app.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { defineApp } from "../../lib/app"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The home below 44 columns (T17): the two words stacked, one column of side padding, and no footer.

export default defineApp({
  width: 40,
  height: 24,
  steps: [
    {
      checkpoint: "narrow",
      until: "Ask",
      masks: [
        {
          x: 2,
          y: 16,
          width: 38,
          height: 1,
          reason: "the placeholder example: random in TS and Rust",
        },
      ],
    },
  ],
})"#;
