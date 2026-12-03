//! Rust counterpart of the TypeScript module `romacode/packages/patchmark/src/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum MathDelimiter {
    Dollar,
    DoubleDollar,
    Paren,
}
impl MathDelimiter {
    pub fn as_str(&self) -> &'static str {
        match self {
            MathDelimiter::Dollar => "dollar",
            MathDelimiter::DoubleDollar => "double-dollar",
            MathDelimiter::Paren => "paren",
        }
    }
}
pub type InlineNode = String /* | { type: "text" */; // original: type InlineNode = | { type: "text"
pub type TableAlign = String /* "left" | "center" | "right" | null */; // original: type TableAlign = "left" | "center" | "right" | null
pub type HeadingLevel = String /* 1 | 2 | 3 | 4 | 5 | 6 */; // original: type HeadingLevel = 1 | 2 | 3 | 4 | 5 | 6
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListItemNode {
    pub checked: Option<String /* boolean | null */>,
    pub blocks: Vec<BlockKind>,
}
pub type BlockKind = String /* | {
      type: "paragraph"
      inlines: InlineNode[]
    }
  | {
      type: "heading"
      level: HeadingLevel
      inlines: InlineNode[]
    }
  | {
      type: "code"
      language?: string
      meta?: string
      source: string
      htmlLiteral?: string
      fence: string
      indented?: boolean
      complete: boolean
    }
  | {
      type: "mermaid"
      source: string
      htmlLiteral?: string
      complete: boolean
    }
  | {
      type: "math"
      source: string
      delimiter: "double-dollar" | "dollar"
      complete: boolean
    }
  | {
      type: "blockquote"
      blocks: BlockKind[]
    }
  | {
      type: "list"
      ordered: boolean
      marker: string
      start?: number
      tight: boolean
      items: ListItemNode[]
    }
  | {
      type: "table"
      align: TableAlign[]
      headers: InlineNode[][]
      rows: InlineNode[][][]
    }
  | {
      type: "html_block"
      raw: string
    }
  | {
      type: "hr"
    }
  | {
      /** Consecutive top-level blocks kept together because an HTML block opened a tag a later block closes 
      type: "group"
      blocks: BlockKind[]
    } */; // original: type BlockKind = | {
      type: "paragraph"
      inlines: InlineNode[]
    }
  | {
      type: "heading"
      level: HeadingLevel
      inlines: InlineNode[]
    }
  | {
      type: "code"
      language?: string
      meta?: string
      source: string
      htmlLiteral?: string
      fence: string
      indented?: boolean
      complete: boolean
    }
  | {
      type: "mermaid"
      source: string
      htmlLiteral?: string
      complete: boolean
    }
  | {
      type: "math"
      source: string
      delimiter: "double-dollar" | "dollar"
      complete: boolean
    }
  | {
      type: "blockquote"
      blocks: BlockKind[]
    }
  | {
      type: "list"
      ordered: boolean
      marker: string
      start?: number
      tight: boolean
      items: ListItemNode[]
    }
  | {
      type: "table"
      align: TableAlign[]
      headers: InlineNode[][]
      rows: InlineNode[][][]
    }
  | {
      type: "html_block"
      raw: string
    }
  | {
      type: "hr"
    }
  | {
      /** Consecutive top-level blocks kept together because an HTML block opened a tag a later block closes 
      type: "group"
      blocks: BlockKind[]
    }
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MarkdownBlock {
    pub id: f64,
    pub start: f64,
    pub end: f64,
    pub raw: String,
    pub status: String /* "streaming" | "settled" */,
    pub kind: BlockKind,
    pub html: Option<String>,
    pub defs: Option<String>,
    pub liveRaw: Option<String>,
}
pub type BlockPatch = String /* | { op: "append" */; // original: type BlockPatch = | { op: "append"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreamFrame {
    pub text: String,
    pub settledOffset: f64,
    pub blocks: String /* ReadonlyArray<MarkdownBlock> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StreamOptions {
    pub gfm: Option<bool>,
    pub math: Option<bool>,
    pub heal: Option<bool>,
    pub holdPendingMarkers: Option<bool>,
    pub settleOnComplete: Option<bool>,
    pub groupHtmlBlocks: Option<bool>,
    pub renderHtml: Option<bool>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"text: string }
  | { type: "strong"; children: InlineNode[] }
  | { type: "em"; children: InlineNode[] }
  | { type: "del"; children: InlineNode[] }
  | { type: "code"; text: string }
  | { type: "math"; source: string; delimiter: MathDelimiter; display: boolean }
  | { type: "link"; href: string; title?: string; children: InlineNode[] }
  | { type: "image"; src: string; alt: string; title?: string; children?: InlineNode[] }
  | { type: "html_inline"; raw: string }
  | { type: "br" }





 block: MarkdownBlock }
  | { op: "replace"; id: number; index: number; block: MarkdownBlock }
  | { op: "finalize"; id: number; index: number; block: MarkdownBlock }
  | { op: "truncate"; keepCount: number }

es: ReadonlyArray<BlockPatch>
  /** Any trailing bare marker held back to prevent 1-frame paragraph-to-heading/list pops */
  heldMarker: string
  /** Exact number of source characters scanned during this step */
  charsScanned: number
}"#;
