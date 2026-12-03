//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/text.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import stringWidth from "string-width"
//   import { splitDiagramLines } from "./text-lines.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramTextBoxSize {
    pub width: f64,
    pub height: f64,
    pub lines: Vec<String>,
}
// Original TypeScript signature (returns number).
pub fn diagramTextWidth(_value: String) {
    // return stringWidth(value)
}
pub const DIAGRAM_LABEL_PADDING_X: i64 = 1;
// Original TypeScript signature (returns string).
pub fn padDiagramLabelLine(_value: String) {
    // const padding = " ".repeat(DIAGRAM_LABEL_PADDING_X)
    //   return `${padding}${value}${padding}`
}
// Original TypeScript signature (returns number).
pub fn measureDiagramLabelWidth(_value: String, _measure___diagramTextWidth: String) {
    // return Math.max(...splitDiagramLines(value).map((line) => measure(line) + DIAGRAM_LABEL_PADDING_X * 2))
}
// Original TypeScript signature (returns DiagramTextBoxSize).
pub fn measureDiagramTextBox(_value: String, _options: String /* { paddingX?: number; paddingY?: number; minInnerWidth?: number } = {} */) {
    // const lines = splitDiagramLines(value)
    //   const innerWidth = Math.max(...lines.map(diagramTextWidth), options.minInnerWidth ?? 1)
    //   return {
    //     width: innerWidth + (options.paddingX ?? 0) * 2,
    //     height: lines.length + (options.paddingY ?? 0) * 2,
    //     lines,
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const graphemeSegmenter = new Intl.Segmenter(undefined, { granularity: "grapheme" })

export function* diagramTextGraphemes(value: string): Generator<string> {
  for (const { segment } of graphemeSegmenter.segment(value)) yield segment
}"#;
