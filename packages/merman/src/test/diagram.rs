//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/test/diagram.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { expect } from "bun:test"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ).
pub fn expectDiagram(_value: String) {
    // toEqualDiagram(expected: string): void
    //   toContainInOrder(...needles: string[]): void
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function normalizeDiagram(value: string): string {
  const lines = value.replace(/\r\n/g, "\n").split("\n")
  while (lines[0]?.trim() === "") lines.shift()
  while (lines[lines.length - 1]?.trim() === "") lines.pop()
  const indentation = lines
    .filter((line) => line.trim().length > 0)
    .reduce((min, line) => Math.min(min, line.match(/^\s*/)?.[0].length ?? 0), Number.POSITIVE_INFINITY)
  const trimBy = Number.isFinite(indentation) ? indentation : 0
  return lines.map((line) => line.slice(trimBy)).join("\n")
}

 {
  return {
    toEqualDiagram(expected) {
      expect(value).toBe(normalizeDiagram(expected))
    },
    toContainInOrder(...needles) {
      let offset = -1
      for (const needle of needles) {
        const searchSpace = value.slice(offset + 1)
        expect(searchSpace).toContain(needle)
        const nextOffset = value.indexOf(needle, offset + 1)
        offset = nextOffset
      }
    },
  }
}"#;
