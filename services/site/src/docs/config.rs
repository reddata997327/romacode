//! Rust counterpart of the TypeScript module `romacode/services/site/src/docs/config.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DocsSet {
    pub id: String /* "latest" | "v1" */,
    pub base: String,
    pub content: String,
    pub files: Vec<String /* readonly string */>,
    pub locales: Option<Vec<String /* readonly string */>>,
    pub noindex: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LatestDocsItem {
    pub id: String,
    pub base: String,
    pub content: String,
    pub files: String,
}

pub fn latestDocs() -> Vec<LatestDocsItem> {
    vec![
        LatestDocsItem { id: "latest", base: "/docs/", content: "services/site/src/docs/content", files: "[\"_build\", \"assets\", \"pagefind\", \"favicon.svg\", \"llms.txt\", \"sitemap.xml\", \"openapi.json\"]" },
    ]
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct V1DocsItem {
    pub id: String,
    pub base: String,
    pub content: String,
    pub files: String,
    pub locales: String,
    pub noindex: String,
}

pub fn v1Docs() -> Vec<V1DocsItem> {
    vec![
        V1DocsItem { id: "v1", base: "/v1/docs/", content: "services/site/src/docs/v1/content", files: "[\"assets\", \"pagefind\", \"llms.txt\", \"theme.json\"]", locales: "[\"ar\", \"bs\", \"da\", \"de\", \"es\", \"fr\", \"it\", \"ja\", \"ko\", \"nb\", \"pl\", \"pt-br\", \"ru\", \"th\", \"tr\", \"zh-cn\", \"zh-tw\"]", noindex: "true" },
    ]
}
pub const docsSets_SOURCE: &str = r#"[latestDocs, v1Docs]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * A set of docs on the site, each mounted at its own path: every page (`/docs/cli/keybinds/`) and every
 * file the pages load or link lives under its `base`. Docs code builds its URLs from it (`docsHref`),
 * and MDX content reads it as `import.meta.env.BASE_URL` (vite.ts), as it did when the docs were their
 * own app. The sets share one stylesheet, script and fonts, under the latest docs' `_build`.
 */
// The V1 docs, in their Starlight app's MDX (vite.ts reads its syntax)."#;
