//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/plugins/fence/tui.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { TextRenderable } from "@romatui/core"
//   import type { Context } from "../../../../plugin/src/tui/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The Pr `fence` test plugin, TypeScript side: a Markdown code-block renderer for `parity` fences that draws each
// line of the fence after a label. parity/scenarios/Pr/fence.app.ts loads this directory through the cli.json
// `plugins` entry; the Rust TUI skips that entry and registers its Rust twin, a renderer claim of the fence
// (`fence_plugin` in crates/tui/tests/all/app.rs).


export default {
  id: "parity.fence",
  setup(context: Context) {
    context.markdown.registerCodeBlockRenderer("parity", (token) => {
      const lines = token.text.split("\n").filter((line) => line.length > 0)
      return new TextRenderable(context.renderer, {
        content: lines.map((line) => `fence plugin: ${line}`).join("\n"),
        fg: context.theme.text.muted,
        height: lines.length,
      })
    })
  },
}"#;
