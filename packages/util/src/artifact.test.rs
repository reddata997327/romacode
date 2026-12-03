//! Rust counterpart of the TypeScript module `romacode/packages/util/src/artifact.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { artifactKind } from "./artifact.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("artifactKind", () => {
  test.each([
    ["shot.PNG", "image"],
    ["logo.svg", "svg"],
    ["song.mp3", "audio"],
    ["demo.mp4", "video"],
    ["clip.webm", "video"],
    ["paper.pdf", "pdf"],
    ["out/index.html", "html"],
    ["README.md", "markdown"],
    ["flow.mmd", "mermaid"],
    ["data.csv", "table"],
    ["data.tsv", "table"],
    ["Inter.woff2", "font"],
    ["report.docx", "document"],
    ["budget.XLSX", "spreadsheet"],
    ["deck.pptx", "presentation"],
    ["legacy.doc", "text"],
    ["src/app.ts", "text"],
    ["Makefile", "text"],
    [".env", "text"],
    ["archive.tar.gz", "text"],
  ] as const)("classifies %s as %s", (path, kind) => {
    expect(artifactKind(path)).toBe(kind)
  })
})"#;
