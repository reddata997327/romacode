//! Rust counterpart of the TypeScript module `romacode/services/site/test/settings-defaults.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect, test } from "bun:test"
//   import { siteSettingsSchema } from "~/component/site/settings"
//   import defaults from "~/component/site/settings-defaults.json"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Production renders these instead of parsing with the schema (settings.ts), so they must be exactly
// what the schema gives, in the same order. Regenerate with `bun script/settings-defaults.ts`.
test("settings-defaults.json matches the settings schema's defaults", () => {
  expect(JSON.stringify(defaults)).toBe(JSON.stringify(siteSettingsSchema().parse({})))
})"#;
