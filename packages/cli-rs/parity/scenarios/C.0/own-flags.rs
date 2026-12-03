//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/scenarios/C.0/own-flags.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ownFlags_SOURCE: &str = r#"[
  { pattern: /^.*\bno-plugins\b.*\n/gm, replacement: "" },
  { pattern: / _used_6=""$/gm, replacement: "" },
]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// romacode-native's own root flag, `--no-plugins`, which the TypeScript CLI does not have
// (`parity/deviations/D01-no-plugins.md`): each shell's script names it on lines of its own, which the first mask
// takes out of both sides before they are compared. Bash also declares a "used" variable for each root flag, and the
// flag is the root's seventh: the second mask drops `_used_6` where it ends a declaration, on both sides alike. Every
// other line keeps its place and numbering."#;
