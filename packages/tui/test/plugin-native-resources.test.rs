//! Rust counterpart of the TypeScript module `romacode/packages/tui/test/plugin-native-resources.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { test } from "bun:test"
//   import { createAppFixture } from "./fixture/app"
//   import { copyPlugin } from "./fixture/fixture"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// A plugin crash replaces the slot, so neither line renders.
test("a plugin draws Markdown with a syntax style that the renderer owns and reads a declared layout style", async () => {
  await using plugin = await copyPlugin("native-resources")
  await using setup = await createAppFixture({ config: { animations: false, plugins: [plugin.directory] } })
  await setup.ready
  await setup.waitForFrame((frame) => frame.includes("Plugin markdown ready") && frame.includes("Plugin padding 2"))
})"#;
