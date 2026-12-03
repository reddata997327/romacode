//! Rust counterpart of the TypeScript module `romacode/packages/patchmark/test/external.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"declare module "commonmark" {
  export class Parser {
    parse(input: string): unknown
  }

  export class HtmlRenderer {
    render(ast: unknown): string
  }
}

declare module "commonmark-spec" {
  export interface SpecTest {
    markdown: string
    html: string
    example: number
    start_line: number
    end_line: number
    section: string
  }

  export const tests: SpecTest[]
}"#;
