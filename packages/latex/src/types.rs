//! Rust counterpart of the TypeScript module `romacode/packages/latex/src/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum MathVariant {
    Normal,
    Bold,
    Italic,
    Sans,
    Monospace,
    DoubleStruck,
    Script,
    Fraktur,
}
impl MathVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            MathVariant::Normal => "normal",
            MathVariant::Bold => "bold",
            MathVariant::Italic => "italic",
            MathVariant::Sans => "sans",
            MathVariant::Monospace => "monospace",
            MathVariant::DoubleStruck => "double-struck",
            MathVariant::Script => "script",
            MathVariant::Fraktur => "fraktur",
        }
    }
}
pub type MathNode = String /* | { type: "row" */; // original: type MathNode = | { type: "row"
#[derive(Debug, Clone, PartialEq)]
pub enum SymbolRole {
    Ordinary,
    Binary,
    Relation,
    Operator,
    Punctuation,
    Opening,
    Closing,
}
impl SymbolRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            SymbolRole::Ordinary => "ordinary",
            SymbolRole::Binary => "binary",
            SymbolRole::Relation => "relation",
            SymbolRole::Operator => "operator",
            SymbolRole::Punctuation => "punctuation",
            SymbolRole::Opening => "opening",
            SymbolRole::Closing => "closing",
        }
    }
}
pub type MatrixEnvironment = String /* | "matrix"
  | "pmatrix"
  | "bmatrix"
  | "Bmatrix"
  | "vmatrix"
  | "Vmatrix"
  | "cases"
  | "aligned"
  | "align"
  | "gathered"
  | "gather"
  | "smallmatrix"
  | "array" */; // original: type MatrixEnvironment = | "matrix"
  | "pmatrix"
  | "bmatrix"
  | "Bmatrix"
  | "vmatrix"
  | "Vmatrix"
  | "cases"
  | "aligned"
  | "align"
  | "gathered"
  | "gather"
  | "smallmatrix"
  | "array"
#[derive(Debug, Clone, PartialEq)]
pub enum AccentKind {
    Hat,
    Widehat,
    Bar,
    Overline,
    Underline,
    Vec,
    Tilde,
    Dot,
    Ddot,
}
impl AccentKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            AccentKind::Hat => "hat",
            AccentKind::Widehat => "widehat",
            AccentKind::Bar => "bar",
            AccentKind::Overline => "overline",
            AccentKind::Underline => "underline",
            AccentKind::Vec => "vec",
            AccentKind::Tilde => "tilde",
            AccentKind::Dot => "dot",
            AccentKind::Ddot => "ddot",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParseOptions {
    pub macros: Option<String /* Readonly<Record<string, string>> */>,
    pub maxExpand: Option<f64>,
    pub maxSourceLength: Option<f64>,
    pub maxExpandedLength: Option<f64>,
    pub maxDepth: Option<f64>,
    pub strict: Option<bool>,
}
#[derive(Debug, Clone, Default)]
pub struct LatexParseError {
}

impl LatexParseError {
    pub fn new(_message: String, _position: f64) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MathStyle {
    pub color: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub dim: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MathCell {
    pub char: String,
    pub style: Option<MathStyle>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MathLayout {
    pub width: f64,
    pub height: f64,
    pub baseline: f64,
    pub cells: String /* ReadonlyArray<ReadonlyArray<MathCell | undefined>> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderLatexOptions {
    pub displayMode: Option<bool>,
    pub compactScripts: Option<bool>,
    pub color: Option<String>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"body: MathNode[] }
  | { type: "symbol"; value: string; role?: SymbolRole }
  | { type: "text"; value: string }
  | { type: "space"; width: number }
  | {
      type: "fraction"
      numerator: MathNode
      denominator: MathNode
      bar: boolean
      numeratorAlign?: "left" | "right"
    }
  | { type: "root"; body: MathNode; index?: MathNode }
  | { type: "scripts"; base: MathNode; superscript?: MathNode; subscript?: MathNode }
  | { type: "delimited"; left: string; body: MathNode; right: string }
  | { type: "matrix"; rows: MathNode[][]; environment: MatrixEnvironment; columns?: string }
  | { type: "brace"; body: MathNode; position: "over" | "under" }
  | { type: "accent"; accent: AccentKind; body: MathNode }
  | { type: "variant"; variant: MathVariant; body: MathNode }
  | { type: "operator"; value: string; limits: boolean }
  | { type: "overunder"; base: MathNode; over?: MathNode; under?: MathNode }
  | { type: "color"; color: string; body: MathNode }"#;
