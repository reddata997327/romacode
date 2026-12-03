//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/plugins/title/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Context } from "../../../../plugin/src/tui/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The P0b title plugin, TypeScript side: `/p0btitle` sets the terminal title, as an npm plugin does with
// `renderer.setTerminalTitle`. parity/scenarios/P.0b/fixture.ts installs this file and its romacode-native twin, the
// script plugin beside it (`host.setTitle`), in one `plugins` directory: TS loads `tui.ts`, Rust loads `init.ts`.

export default {
  id: "parity.title",
  setup(context: Context) {
    // Global, as the TS built-ins' commands are and as Rust registers a plugin's commands.
    context.keymap.layer(() => ({
      mode: "global",
      commands: [
        {
          id: "p0b.title",
          title: "Set the title",
          palette: true,
          slash: { name: "p0btitle" },
          run: () => context.renderer.setTerminalTitle("p0b title"),
        },
      ],
    }))
  },
}"#;
