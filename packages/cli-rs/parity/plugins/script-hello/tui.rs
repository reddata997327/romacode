//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/plugins/script-hello/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "../../../../plugin/src/tui/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The script quick start's TypeScript twin: `/hello` shows a toast, and a muted line closes the home
// footer. parity/scenarios/P.script/hello.script-pty.ts installs this file beside the script plugin
// (`crates/plugin/examples/script/hello`) in one `plugins` directory: TS loads `tui.tsx`, Rust loads
// `plugin.toml` and `init.ts`.

export default {
  id: "example.script-hello",
  setup(context: Context) {
    context.keymap.layer(() => ({
      mode: "global",
      commands: [
        {
          id: "hello.greet",
          title: "Say hello",
          palette: true,
          slash: { name: "hello" },
          run: () => context.ui.toast.show({ variant: "success", message: "Hello from a plugin" }),
        },
      ],
    }))
    context.ui.slot({
      append: "home.footer",
      render: () => <text fg={context.theme.text.muted}>hello</text>,
    })
  },
}"#;
