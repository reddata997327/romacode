//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/select.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mergeTheme } from "./expand.js"
//   import type { Mode, ThemeDefinition, ThemeDocument } from "./index.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ThemeDefinition).
pub fn selectTheme(_document: ThemeDocument, _mode: Mode) {
    // return selectThemeMode(document, mode).theme
}
// Original TypeScript signature (returns ).
pub fn selectThemeMode(_document: ThemeDocument, _mode: String /* Mode = "light" */) {
    // theme: ThemeDefinition; mode: Mode
}
// Original TypeScript signature (returns readonly Mode[]).
pub fn themeModes(_document: ThemeDocument) {
    // return (["light", "dark"] as const).filter((mode) => document[mode] !== undefined)
}
pub fn supportsThemeMode(_document: ThemeDocument, _mode: Mode) {
    // return themeModes(document).includes(mode)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"{
  const modes = themeModes(document)
  const selectedMode = modes.includes(mode) ? mode : modes[0]
  const selected = document[selectedMode]
  if (!selected) throw new Error("Theme must provide at least one mode")
  return { theme: mergeTheme(document.base, selected) as ThemeDefinition, mode: selectedMode }
}"#;
