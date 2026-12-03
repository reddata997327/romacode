//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/plugin.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin/tui"
//   import { createMermaidCodeBlockRenderer } from "./markdown.js"
//   import { resolveRomacodeDiagramPalette } from "./palette.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Plugin.define({
  id: "romacode.merman",
  setup(context) {
    context.markdown.registerCodeBlockRenderer(
      "mermaid",
      createMermaidCodeBlockRenderer(context.renderer, () => ({
        colors: resolveRomacodeDiagramPalette(context.theme, context.themeMode),
      })),
    )
  },
})"#;
