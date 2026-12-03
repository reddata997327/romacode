//! Rust counterpart of the TypeScript module `romacode/packages/latex/src/parser.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { parseLatex } from "./parser"
//   import { LatexParseError } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"describe("parseLatex", () => {
  test("parses fractions and scripts structurally", () => {
    expect(parseLatex(String.raw`\frac{x^2+1}{y_0}`)).toMatchObject({
      type: "fraction",
      bar: true,
      numerator: { type: "row" },
      denominator: { type: "scripts" },
    })
  })

  test("parses matrix environments into rows and cells", () => {
    expect(parseLatex(String.raw`\begin{pmatrix}a & b \\ c & d\end{pmatrix}`)).toMatchObject({
      type: "matrix",
      environment: "pmatrix",
      rows: [
        [
          { type: "symbol", value: "a" },
          { type: "symbol", value: "b" },
        ],
        [
          { type: "symbol", value: "c" },
          { type: "symbol", value: "d" },
        ],
      ],
    })
  })

  test("accepts array column specs and starred alignment environments", () => {
    expect(parseLatex(String.raw`\begin{array}{cc}a & b \\ c & d\end{array}`)).toMatchObject({
      type: "matrix",
      environment: "array",
      columns: "cc",
      rows: [
        [{}, {}],
        [{}, {}],
      ],
    })
    expect(parseLatex(String.raw`\begin{align*}a &= b \\ c &= d\end{align*}`)).toMatchObject({
      type: "matrix",
      environment: "align",
    })
  })

  test("preserves double norm delimiters without changing single bars", () => {
    expect(parseLatex(String.raw`\|v\|`, { strict: true })).toMatchObject({
      type: "row",
      body: [{ value: "║" }, { value: "v" }, { value: "║" }],
    })
    expect(parseLatex(String.raw`\left\|v\right\|`, { strict: true })).toMatchObject({
      type: "delimited",
      left: "║",
      right: "║",
    })
    expect(parseLatex(String.raw`\left|v\right|`, { strict: true })).toMatchObject({
      type: "delimited",
      left: "│",
      right: "│",
    })
  })

  test("matches the whole right command and keeps nested delimiters", () => {
    expect(parseLatex(String.raw`\left(A\rightarrow B\right)`, { strict: true })).toMatchObject({
      type: "delimited",
      left: "(",
      body: { type: "row", body: [{ value: "A" }, { value: "→" }, { value: "B" }] },
      right: ")",
    })
    expect(parseLatex(String.raw`\left(\left[A\right]\rightharpoonup B\right)`)).toMatchObject({
      type: "delimited",
      body: { type: "row", body: [{ type: "delimited" }, { value: "⇀" }, { value: "B" }] },
    })
    expect(() => parseLatex(String.raw`\left(A\rightarrow B`, { strict: true })).toThrow(/Missing \\right/)
    expect(() => parseLatex(String.raw`\left(A\rightward B\right)`, { strict: true })).toThrow(
      /Unsupported command \\rightward/,
    )
  })

  test("accepts empty leading, interior, and trailing environment cells", () => {
    expect(parseLatex(String.raw`\begin{aligned}&=x\\&=y\end{aligned}`, { strict: true })).toMatchObject({
      type: "matrix",
      environment: "aligned",
      rows: [
        [
          { type: "row", body: [] },
          { type: "row", body: [{ value: "=" }, { value: "x" }] },
        ],
        [
          { type: "row", body: [] },
          { type: "row", body: [{ value: "=" }, { value: "y" }] },
        ],
      ],
    })
    expect(parseLatex(String.raw`\begin{matrix}a&&\\&b&\end{matrix}`, { strict: true })).toMatchObject({
      type: "matrix",
      rows: [
        [{ value: "a" }, { type: "row", body: [] }, { type: "row", body: [] }],
        [{ type: "row", body: [] }, { value: "b" }, { type: "row", body: [] }],
      ],
    })
    expect(parseLatex(String.raw`\begin{matrix}a\\\end{matrix}`)).toMatchObject({ rows: [[{ value: "a" }]] })
    expect(parseLatex(String.raw`\begin{matrix}\\\end{matrix}`)).toMatchObject({ rows: [[{ type: "row", body: [] }]] })
  })

  test("parses displaylines as separate gathered rows", () => {
    expect(parseLatex(String.raw`\displaylines{x=1\\y=2}`, { strict: true })).toMatchObject({
      type: "matrix",
      environment: "gathered",
      rows: [
        [{ type: "row", body: [{ value: "x" }, { value: "=" }, { value: "1" }] }],
        [{ type: "row", body: [{ value: "y" }, { value: "=" }, { value: "2" }] }],
      ],
    })
    expect(parseLatex(String.raw`\displaylines{\frac{1}{2}\\{y}}+z`)).toMatchObject({
      type: "row",
      body: [{ type: "matrix", rows: [[{ type: "fraction" }], [{ value: "y" }]] }, { value: "+" }, { value: "z" }],
    })
    expect(() => parseLatex(String.raw`\displaylines[l]{x\\y}`, { strict: true })).toThrow(LatexParseError)
    expect(() => parseLatex(String.raw`\displaylines{x\\y`, { strict: true })).toThrow(LatexParseError)
  })

  test.each([
    ["", undefined],
    ["[]", undefined],
    ["[l]", "left"],
    ["[r]", "right"],
  ] as const)("parses continued fraction alignment %s before its arguments", (option, numeratorAlign) => {
    expect(parseLatex(String.raw`\cfrac${option}{1}{23}`, { strict: true })).toEqual({
      type: "fraction",
      numerator: { type: "symbol", value: "1", role: "ordinary" },
      denominator: {
        type: "row",
        body: [
          { type: "symbol", value: "2", role: "ordinary" },
          { type: "symbol", value: "3", role: "ordinary" },
        ],
      },
      bar: true,
      ...(numeratorAlign ? { numeratorAlign } : {}),
    })
  })

  test.each(["[c]", "[lr]", "[left]", "[l"])("rejects unsupported continued fraction alignment %s", (option) => {
    expect(() => parseLatex(String.raw`\cfrac${option}{1}{2}`, { strict: true })).toThrow(LatexParseError)
  })

  test("retains normalized array columns including edge and double rules", () => {
    expect(parseLatex(String.raw`\begin{array}{ | l || c r | }a&b&c\end{array}`, { strict: true })).toMatchObject({
      type: "matrix",
      environment: "array",
      columns: "|l||cr|",
    })
  })

  test.each(["", "||", "p{2cm}", "*{2}{c}", "c@{}c", "lXr"])("rejects unsupported array columns %s", (columns) => {
    expect(() => parseLatex(String.raw`\begin{array}{${columns}}a\end{array}`, { strict: true })).toThrow(
      LatexParseError,
    )
  })

  test("requires an array column specification", () =>"#;
