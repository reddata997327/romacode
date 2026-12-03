//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/plugins/other/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "../../../../plugin/src/tui/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The distractor of the views machine (parity/machines/plugins.json): a second plugin beside life whose setup throws,
// with its own cause, under the option fail. Its romacode-native twin is init.ts beside it.

export default {
  id: "parity.other",
  setup(context: Context) {
    if (context.options?.fail) throw new Error("other setup fails as it loads")
  },
}"#;
