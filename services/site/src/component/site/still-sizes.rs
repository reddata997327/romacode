//! Rust counterpart of the TypeScript module `romacode/services/site/src/component/site/still-sizes.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct StillSizesItem {
    pub card: String,
    pub hero: String,
    pub clip: String,
}

pub fn stillSizes() -> Vec<StillSizesItem> {
    vec![
        StillSizesItem { card: "(max-width: 40rem) 90vw, 342px", hero: "(min-width: 90rem) 1344px, 100vw", clip: "(max-width: 40rem) 90vw, 385px" },
    ]
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The display sizes the stills are made for, as `sizes` values (no framework code, for the static pages' script too). */"#;
