//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/canvas.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import stringWidth from "string-width"
//   import { diagramTextGraphemes } from "./text.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type DiagramCanvasCell = String /* object> = {
  char: string
  style?: Style
} & Partial<Metadata> */; // original: type DiagramCanvasCell = object> = {
  char: string
  style?: Style
} & Partial<Metadata>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramCanvasRun {
    pub text: String,
    pub style: Style,
    pub cell: String /* DiagramCanvasCell<Style, Metadata> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramCanvasOptions {
    pub measure: Option<String /* (text: string) => number */>,
    pub mergeCell: Option<String /* ( */>,
    pub existing: String /* DiagramCanvasCell<Style, Metadata>, */,
    pub incoming: String /* DiagramCanvasCell<Style, Metadata>, */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramCanvasTextOptions {
    pub trimTop: Option<bool>,
    pub trimBottom: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramCanvasTextSize {
    pub width: f64,
    pub height: f64,
}
pub type DiagramCanvasTextMetadata = String /* | Partial<Metadata>
  | ((x: number, y: number) => Partial<Metadata>) */; // original: type DiagramCanvasTextMetadata = | Partial<Metadata>
  | ((x: number, y: number) => Partial<Metadata>)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramCanvasRunOptions {
    pub key: Option<Vec<String /* (cell: DiagramCanvasCell<Style, Metadata>) => readonly unknown */>>,
    pub trimTop: Option<bool>,
    pub trimBottom: Option<bool>,
}
#[derive(Debug, Clone, Default)]
pub struct DiagramCanvasSizeError {
}

impl DiagramCanvasSizeError {
    pub fn new(_readonly_width__number: String, _readonly_height__number: String) -> Self {
        Default::default()
    }

}
#[derive(Debug, Clone, Default)]
pub struct DiagramCanvas {
}

impl DiagramCanvas {
    pub fn new(_readonly_width__number: String, _readonly_height__number: String, _options: String /* DiagramCanvasOptions<Style */, _Metadata______: String) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns ReadonlyArray<ReadonlyArray<Readonly<DiagramCanvasCell<Style, Metadata>>>>).
    pub fn rows() {
        // rows(): ReadonlyArray<ReadonlyArray<Readonly<DiagramCanvasCell<Style, Metadata>>>> {
        //     return this.cells
    }
    // Original TypeScript signature (returns string).
    pub fn rowText(_row: String /* Array<DiagramCanvasCell<Style */, _Metadata__: String, _rowEnd: f64) {
        // private rowText(row: Array<DiagramCanvasCell<Style, Metadata>>, rowEnd: number): string {
        //     return row
        //       .slice(0, rowEnd)
        //       .map((cell) => cell.char)
        //       .join("")
    }
    // Original TypeScript signature (returns ).
    pub fn textRowRange(_trimTop: bool, _trimBottom: bool) {
        // private textRowRange(trimTop: boolean, trimBottom: boolean): { start: number; end: number
    }
    pub fn setCell(_x: f64, _y: f64, _char: String, _style: Style, _metadata: String /* Partial<Metadata> */) {
        // setCell(x: number, y: number, char: string, style?: Style, metadata?: Partial<Metadata>): void {
        //     this.writeCell(x, y, char, style, metadata, true)
    }
    pub fn replaceCell(_x: f64, _y: f64, _char: String, _style: Style, _metadata: String /* Partial<Metadata> */) {
        // replaceCell(x: number, y: number, char: string, style?: Style, metadata?: Partial<Metadata>): void {
        //     this.writeCell(x, y, char, style, metadata, false)
    }
    pub fn writeCell(_x: f64, _y: f64, _char: String, _style: Style, _metadata: String /* Partial<Metadata> */, _merge: bool) {
        // private writeCell(
        //     x: number,
        //     y: number,
        //     char: string,
        //     style: Style | undefined,
        //     metadata: Partial<Metadata> | undefined,
        //     merge: boolean,
        //   ): void {
        //     if (y < 0 || y >= this.cells.length || x < 0 || x >= this.cells[y]!.length) return
        //     const incoming = { char, style, ...metadata } as DiagramCanvasCell<Style, Metadata>
        //     const cell = merge ? (this.mergeCell?.(this.cells[y]![x]!, incoming) ?? incoming) : incoming
        //     this.cells[y]![x] = cell
        //     if (cell.char !== " ") {
        //       this.rowEnds[y] = Math.max(this.rowEnds[y]!, x + 1)
        //     } else if (this.rowEnds[y] === x + 1) {
        //       let end = x
        //       while (end > 0 && this.cells[y]![end - 1]?.char === " ") end -= 1
        //       this.rowEnds[y] = end
        //     }
    }
    // Original TypeScript signature (returns Readonly<DiagramCanvasCell<Style, Metadata>> | undefined).
    pub fn getCell(_x: f64, _y: f64) {
        // getCell(x: number, y: number): Readonly<DiagramCanvasCell<Style, Metadata>> | undefined {
        //     return this.cells[y]?.[x]
    }
    pub fn setText(_x: f64, _y: f64, _text: String, _style: Style, _metadata: String /* DiagramCanvasTextMetadata<Metadata> */) {
        // setText(x: number, y: number, text: string, style?: Style, metadata?: DiagramCanvasTextMetadata<Metadata>): void {
        //     const metadataAt = (cellX: number) => (typeof metadata === "function" ? metadata(cellX, y) : metadata)
        //     if (this.measure === stringWidth && /^[\x20-\x7e]*$/.test(text)) {
        //       for (let index = 0; index < text.length; index++) {
        //         this.setCell(x + index, y, text[index]!, style, metadataAt(x + index))
        //       }
        //       return
        //     }
        //
        //     let offset = 0
        //     for (const grapheme of diagramTextGraphemes(text)) {
        //       const width = Math.max(1, this.measure(grapheme))
        //       if (x + offset < 0 || x + offset + width > this.width) {
        //         offset += width
        //         continue
        //       }
        //       this.setCell(x + offset, y, grapheme, style, metadataAt(x + offset))
        //       for (let continuation = 1; continuation < width; continuation++) {
        //         this.setCell(x + offset + continuation, y, "", style, metadataAt(x + offset + continuation))
        //       }
        //       offset += width
        //     }
    }
    // Original TypeScript signature (returns metadata)
        if (this.measure === stringWidth && /^[\x20-\x7e]*$/.test(text))).
    pub fn metadata(_cellX: String, _y: String) {
        // metadata(cellX, y) : metadata)
        //     if (this.measure === stringWidth && /^[\x20-\x7e]*$/.test(text)) {
        //       for (let index = 0; index < text.length; index++) {
        //         this.setCell(x + index, y, text[index]!, style, metadataAt(x + index))
        //       }
        //       return
    }
    // Original TypeScript signature (returns string).
    pub fn toString(_options: String /* DiagramCanvasTextOptions = {} */) {
        // toString(options: DiagramCanvasTextOptions = {
    }
    // Original TypeScript signature (returns DiagramCanvasTextSize).
    pub fn getTextSize(_options: String /* DiagramCanvasTextOptions = {} */) {
        // getTextSize(options: DiagramCanvasTextOptions = {
    }
    // Original TypeScript signature (returns number).
    pub fn getTextHeight(_options: String /* DiagramCanvasTextOptions = {} */) {
        // getTextHeight(options: DiagramCanvasTextOptions = {
    }
    // Original TypeScript signature (returns currentCell.style === cell.style)
            if (!sameRun)).
    pub fn sameKey(_currentKey: String, _nextKey_: String) {
        // sameKey(currentKey, nextKey!) : currentCell.style === cell.style)
        //         if (!sameRun) {
        //           flush()
        //           currentCell = cell
        //           currentKey = nextKey
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const MAX_DIAGRAM_CELLS = 250_000



function createEmptyCell<Style extends string, Metadata extends object>(): DiagramCanvasCell<Style, Metadata> {
  return { char: " " } as DiagramCanvasCell<Style, Metadata>
}

function sameKey(left: readonly unknown[] | undefined, right: readonly unknown[]): boolean {
  return Boolean(left && left.length === right.length && left.every((value, index) => Object.is(value, right[index])))
}"#;
