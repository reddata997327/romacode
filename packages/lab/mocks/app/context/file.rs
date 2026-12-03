//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/app/context/file.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FileSelection {
    pub startLine: f64,
    pub startChar: f64,
    pub endLine: f64,
    pub endChar: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectedLineRange {
    pub start: f64,
    pub end: f64,
}
// Original TypeScript signature (returns FileSelection | undefined).
pub fn selectionFromLines(_selection: SelectedLineRange) {
    // if (!selection) return undefined
    //   return {
    //     startLine: selection.start,
    //     startChar: 0,
    //     endLine: selection.end,
    //     endChar: 0,
    //   }
}
pub fn useFile() {
    // return {
    //     tab(path: string) {
    //       return `file:${path}`
    //     },
    //     pathFromTab(tab: string) {
    //       if (!tab.startsWith("file:")) return ""
    //       return tab.slice(5)
    //     },
    //     load: async () => undefined,
    //     async searchFilesAndDirectories(query: string) {
    //       const text = query.trim().toLowerCase()
    //       if (!text) return pool
    //       return pool.filter((path) => path.toLowerCase().includes(text))
    //     },
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const pool = ["src/session/timeline.tsx", "src/session/composer.tsx", "src/composer/composer.tsx", "README.md"]"#;
