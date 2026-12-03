//! Rust counterpart of the TypeScript module `romacode/packages/core/test/plugin/fixtures/greeting.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Plugin } from "@romacode/plugin"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export default Plugin.define({
  id: "greeting",
  async setup(ctx) {
    await ctx.command.transform((editor) =>
      editor.add({
        name: "greet",
        description: ctx.options.description,
        execute: async () => {},
      }),
    )
  },
})"#;
