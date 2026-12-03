//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/fixture/plugin/client-reads/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Reads messages through the plugin client, whose files must stay inline bytes.
export default Plugin.define({
  id: "fixture.client-reads",
  setup(context) {
    void context.client.message.list({ sessionID: "ses_plugin_probe" })
  },
})"#;
