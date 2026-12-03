//! Rust counterpart of the TypeScript module `romacode/packages/theme/src/tui/v1.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { RGBA } from "@opentui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Theme {
    pub primary: RGBA,
    pub secondary: RGBA,
    pub accent: RGBA,
    pub error: RGBA,
    pub warning: RGBA,
    pub success: RGBA,
    pub info: RGBA,
    pub text: RGBA,
    pub textMuted: RGBA,
    pub selectedListItemText: RGBA,
    pub background: RGBA,
    pub backgroundPanel: RGBA,
    pub backgroundElement: RGBA,
    pub backgroundMenu: RGBA,
    pub border: RGBA,
    pub borderActive: RGBA,
    pub borderSubtle: RGBA,
    pub diffAdded: RGBA,
    pub diffRemoved: RGBA,
    pub diffContext: RGBA,
    pub diffHunkHeader: RGBA,
    pub diffHighlightAdded: RGBA,
    pub diffHighlightRemoved: RGBA,
    pub diffAddedBg: RGBA,
    pub diffRemovedBg: RGBA,
    pub diffContextBg: RGBA,
    pub diffLineNumber: RGBA,
    pub diffAddedLineNumberBg: RGBA,
    pub diffRemovedLineNumberBg: RGBA,
    pub markdownText: RGBA,
    pub markdownHeading: RGBA,
    pub markdownLink: RGBA,
    pub markdownLinkText: RGBA,
    pub markdownCode: RGBA,
    pub markdownBlockQuote: RGBA,
    pub markdownEmph: RGBA,
    pub markdownStrong: RGBA,
    pub markdownHorizontalRule: RGBA,
    pub markdownListItem: RGBA,
    pub markdownListEnumeration: RGBA,
    pub markdownImage: RGBA,
    pub markdownImageText: RGBA,
    pub markdownCodeBlock: RGBA,
    pub syntaxComment: RGBA,
    pub syntaxKeyword: RGBA,
    pub syntaxFunction: RGBA,
    pub syntaxVariable: RGBA,
    pub syntaxString: RGBA,
    pub syntaxNumber: RGBA,
    pub syntaxType: RGBA,
    pub syntaxOperator: RGBA,
    pub syntaxPunctuation: RGBA,
    pub thinkingOpacity: f64,
    pub _hasSelectedListItemText: bool,
}
pub type ThemeColor = String /* Exclude<keyof Theme, "thinkingOpacity" | "_hasSelectedListItemText"> */; // original: type ThemeColor = Exclude<keyof Theme, "thinkingOpacity" | "_hasSelectedListItemText">
pub type HexColor = String /* `#${string}` */; // original: type HexColor = `#${string}`
pub type RefName = String; // original: type RefName = string
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Variant {
    pub dark: String /* HexColor | RefName */,
    pub light: String /* HexColor | RefName */,
}
pub type ColorValue = String /* HexColor | RefName | Variant | RGBA | number */; // original: type ColorValue = HexColor | RefName | Variant | RGBA | number
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ThemeV1Json {
    pub _schema: Option<String>,
    pub defs: Option<String /* Record<string, HexColor | RefName> */>,
    pub theme: String /* Omit<Record<ThemeColor, ColorValue>, "selectedListItemText" | "backgroundMenu"> & { */,
    pub selectedListItemText: Option<ColorValue>,
    pub backgroundMenu: Option<ColorValue>,
    pub thinkingOpacity: Option<f64>,
}
