//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/script/gen/themes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { DEFAULT_THEMES, getRomacodeClassicTheme, getRomacodeTheme, parseTheme } from "../../../tui/src/theme/index.ts"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Writes crates/ui/src/theme/generated/themes.json: every built-in theme as the V2 document the TypeScript TUI
// resolves under the `new-designs` experiment, so the Rust resolver starts from the same documents. V1 themes are
// migrated here, once per migration: `mini` is the `migrateV1` document, as mini parses without the experiment.

const output = new URL("../../crates/ui/src/theme/generated/themes.json", import.meta.url).pathname

// The order of the theme context's list (`allThemes`): the V1 defaults, romacode, then romacode-classic.
const themes = [
  ...Object.entries(DEFAULT_THEMES).map(([name, source]) => ({
    name,
    document: parseTheme(source, name, { newDesigns: true }),
    mini: parseTheme(source, name),
  })),
  { name: "romacode", document: getRomacodeTheme() },
  { name: "romacode-classic", document: getRomacodeClassicTheme() },
]

// One theme per line keeps the committed file small and its diffs readable.
const lines = themes.map((theme) => JSON.stringify(theme)).join(",\n")
await Bun.write(output, `{"themes":[\n${lines}\n]}\n`)
console.log(`themes: wrote ${themes.length} themes to ${output}`)"#;
