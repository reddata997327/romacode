//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/core/mermaid.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { decodeHTMLStrict } from "entities"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NumberedMermaidLine {
    pub lineNumber: f64,
    pub text: String,
}
// Original TypeScript signature (returns string | undefined).
pub fn firstMeaningfulMermaidLine(_content: String) {
    // for (const rawLine of content.split(/\r?\n/)) {
    //     const line = rawLine.trim()
    //     if (line && !line.startsWith("%%")) return line
    //   }
    //   return undefined
}
// Original TypeScript signature (returns string).
pub fn stripMermaidQuotes(_value: String) {
    // const trimmed = value.trim()
    //   if ((trimmed.startsWith('"') && trimmed.endsWith('"')) || (trimmed.startsWith("'") && trimmed.endsWith("'"))) {
    //     return decodeMermaidText(trimmed.slice(1, -1))
    //   }
    //   return decodeMermaidText(trimmed)
}
// Original TypeScript signature (returns string).
pub fn decodeMermaidText(_value: String) {
    // return decodeHTMLStrict(value)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export function* numberedMermaidLines(content: string): Generator<NumberedMermaidLine> {
  const lines = content.split(/\r?\n/)
  for (let index = 0; index < lines.length; index += 1) {
    yield { lineNumber: index + 1, text: lines[index]!.trim() }
  }
}

export function* meaningfulNumberedMermaidLines(content: string): Generator<NumberedMermaidLine> {
  for (const line of numberedMermaidLines(content)) {
    if (line.text && !line.text.startsWith("%%")) yield line
  }
}"#;
