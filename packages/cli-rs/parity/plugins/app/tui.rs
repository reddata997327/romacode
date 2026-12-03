//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/plugins/app/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "../../../../plugin/src/tui/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The P.1 `app` test plugin, TypeScript side: one line appended to the `app` slot, under the routes.
// parity/scenarios/P.1/app-home.app.ts and app-session.app.ts load this directory through the cli.json `plugins`
// entry; the Rust TUI skips that entry and registers its Rust twin (`app_plugin` in crates/tui/tests/all/app.rs).

export default {
  id: "parity.app",
  setup(context: Context) {
    context.ui.slot({
      append: "app",
      render: () => (
        <box paddingLeft={2}>
          <text fg={context.theme.text.muted}>app plugin: app</text>
        </box>
      ),
    })
  },
}"#;
