//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/text-lines.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramTextRun {
    pub text: String,
    pub italic: bool,
    pub bold: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DiagramTextLine {
    pub text: String,
    pub runs: Vec<DiagramTextRun>,
}
// Original TypeScript signature (returns DiagramTextLine[]).
pub fn parseDiagramTextLines(_value: String) {
    // return value.split(/<br\s*\/?>/i).map((line) => {
    //     const runs: DiagramTextRun[] = []
    //     const source = line.trim()
    //     const tag = /<(\/?)(i|em|b|strong)\s*>/gi
    //     let italic = false
    //     let bold = false
    //     let offset = 0
    //
    //     for (const match of source.matchAll(tag)) {
    //       if (match.index > offset) runs.push({ text: source.slice(offset, match.index), italic, bold })
    //       const open = match[1] === ""
    //       if (/^(?:i|em)$/i.test(match[2]!)) italic = open
    //       if (/^(?:b|strong)$/i.test(match[2]!)) bold = open
    //       offset = match.index + match[0].length
    //     }
    //     if (offset < source.length) runs.push({ text: source.slice(offset), italic, bold })
    //
    //     return { text: runs.map((run) => run.text).join(""), runs }
    //   })
}
// Original TypeScript signature (returns string[]).
pub fn splitDiagramLines(_value: String) {
    // return parseDiagramTextLines(value).map((line) => line.text)
}
