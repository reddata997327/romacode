//! Rust counterpart of the TypeScript module `romacode/packages/cli-rs/parity/oracle/P.2-latex.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { renderLatex } from "../../../latex/src/render"
//   import { LatexParseError, type RenderLatexOptions } from "../../../latex/src/types"
//   import { records } from "../lib/records"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// P-ORACLE for crates/latex: the TypeScript renderLatex (packages/latex/src/render.ts) in strict mode, as the
// plugin calls it, over every source in packages/latex/src/*.test.ts, common textbook formulas, and the rows the Rust
// tests once asserted by hand; a few rows run with `strict: false`. Writes parity/fixtures/P.2/layouts.json;
// crates/latex/src/tests.rs expects the same text, geometry, cell styles, and parse failures.



const tests = [
  // render.test.ts
  String.raw`\frac{x+1}{y-1}`,
  String.raw`E = mc^2`,
  String.raw`a_n`,
  String.raw`x_i^2`,
  String.raw`x^{}`,
  String.raw`x_{}`,
  String.raw`x^{}_{}`,
  String.raw`x^m_1`,
  String.raw`x^2_q`,
  String.raw`x^{\frac{1}{2}}_1`,
  String.raw`\sum_1^n`,
  String.raw`P = \binom{n}{k}`,
  String.raw`\sqrt{x^2+y^2}`,
  String.raw`\begin{pmatrix}a & b \\ c & d\end{pmatrix}`,
  String.raw`\sum_{i=1}^{n} i^2`,
  String.raw`\frac{1}{2}`,
  String.raw`\mathbb{R} \to \mathcal{C} \times \mathfrak{g}`,
  String.raw`\mathbf{\mathsf{\textcolor{red}{\mathit{x}}}}`,
  String.raw`\frac{1}{1+\frac{1}{x}}`,
  String.raw`\left[\frac{-b \pm \sqrt{b^2-4ac}}{2a}\right]`,
  String.raw`\not\rightarrow`,
  String.raw`x\in[0,1]`,
  String.raw`[-1,1]`,
  // layout.test.ts
  ...[String.raw`\sqrt{x}`, String.raw`\begin{pmatrix}a&b\\c&d\end{pmatrix}`, String.raw`\underbrace{abcd}`, String.raw`\overbrace{abcd}`, String.raw`\sum`].flatMap(
    (source) => [source, ...["^{}", "_{}", "^{}_{}"].map((scripts) => source + scripts)],
  ),
  String.raw`\overbrace{abcd}^{n}`,
  String.raw`\underbrace{abcd}_{n}`,
  String.raw`\begin{pmatrix}a&b\\c&d\end{pmatrix}^2`,
  String.raw`\begin{cases}x & x>0\\x^2+1 & x\le0\end{cases}`,
  String.raw`\begin{array}{l|r}\text{a}&\text{wide}\\\text{long}&\text{b}\end{array}`,
  String.raw`\begin{array}{|l||r|}\text{a}&\text{b}\\\text{long}&\text{c}\end{array}`,
  String.raw`\cfrac[l]{\text{1}}{\text{12345}}`,
  String.raw`\cfrac[r]{\text{1}}{\text{12345}}`,
  String.raw`\overbrace{a + b + c}^{n}`,
  String.raw`\underbrace{a + b + c}_{n}`,
  // root.test.ts
  ...[
    ["x", String.raw`\frac{1}{2}`],
    ["x", String.raw`\sqrt{n}`],
    ["x", "123456789"],
    ["x", String.raw`\frac{123456789}{\frac{n}{m}}`],
    [String.raw`\frac{a}{b}`, "3"],
    [String.raw`\sqrt{\frac{a}{b}}`, String.raw`\sqrt{\frac{n}{m}}`],
    [String.raw`\text{界}`, String.raw`\text{次}`],
    ["", String.raw`\frac{1}{2}`],
  ].map(([body, index]) => String.raw`\sqrt[\textcolor{blue}{${index}}]{\textcolor{red}{${body}}}`),
  String.raw`\sqrt{\sqrt{\sqrt{x}}}`,
  String.raw`\sqrt{\frac{a}{b}}`,
  String.raw`\sqrt[3]{x}`,
  String.raw`\sqrt[\frac{1}{2}]{x}`,
  String.raw`\sqrt[\sqrt{n}]{x}`,
  // parser-render.test.ts
  String.raw`\|v\|`,
  String.raw`\left\|v\right\|`,
  String.raw`\left|v\right|`,
  String.raw`\left(A\rightarrow B\right)`,
  String.raw`\left\lbrace x\right\rbrace`,
  String.raw`\operatorname{arg\,max} x`,
  String.raw`\textrm{if }x`,
  String.raw`\displaylines{x=1\\y=2}`,
  String.raw`\begin{aligned}&=x\\&=y\end{aligned}`,
  String.raw`\begin{aligned}{}&=x\\{}&=y\end{aligned}`,
  // parser.test.ts
  String.raw`\frac{x^2+1}{y_0}`,
  String.raw`\begin{array}{cc}a & b \\ c & d\end{array}`,
  String.raw`\begin{align*}a &= b \\ c &= d\end{align*}`,
  String.raw`\left(\left[A\right]\rightharpoonup B\right)`,
  String.raw`\left(A\rightarrow B`,
  String.raw`\left(A\rightward B\right)`,
  String.raw`\begin{matrix}a&&\\&b&\end{matrix}`,
  String.raw`\begin{matrix}a\\\end{matrix}`,
  String.raw`\begin{matrix}\\\end{matrix}`,
  String.raw`\displaylines{\frac{1}{2}\\{y}}+z`,
  String.raw`\displaylines[l]{x\\y}`,
  String.raw`\displaylines{x\\y`,
  ...["", "[]", "[l]", "[r]", "[c]", "[lr]", "[left]", "[l"].map((option) => String.raw`\cfrac${option}{1}{23}`),
  String.raw`\begin{array}{ | l || c r | }a&b&c\end{array}`,
  ...["", "||", "p{2cm}", "*{2}{c}", "c@{}c", "lXr"].map((columns) => String.raw`\begin{array}{${columns}}a\end{array}`),
  String.raw`\begin{array}a&b\end{array}`,
  String.raw`\overbrace{a+b}^{n}`,
  String.raw`\underbrace{x}_{k}`,
  String.raw`\lbrace x\rbrace`,
  String.raw`\left\unknown x\right)`,
  String.raw`\left(x\right\unknown`,
  String.raw`\big\unknown`,
  String.raw`\left(x\middle\unknown y\right)`,
  String.raw`\definitelyUnknown{x}`,
  String.raw`\text{left \{ only}`,
  String.raw`\text{right \} only}`,
  String.raw`\operatorname*{arg\,max}_{x}`,
  String.raw`\int\limits_0^1`,
  String.raw`\sum\nolimits_{i=1}`,
  String.raw`\operatorname{arg\,max}`,
  String.raw`\textrm{ if }`,
  String.raw`\begin{matrix}]`,
  String.raw`\begin{matrix}x}`,
  String.raw`\begin{matrix}&}`,
  String.raw`a\ b`,
  String.raw`\forall \varepsilon>0\ \exists K\in\mathbb{N}`,
  "a\\\nb",
  "a\\\tb",
  "a\\\r\nb",
  "{".repeat(300) + "x" + "}".repeat(300),
  // markdown.test.ts
  String.raw`\frac{1}{`,
  String.raw`\unsupported{x}`,
  String.raw`\cfrac[x]{1}{2}`,
  String.raw`\begin{array}{p{2cm}}x\end{array}`,
  String.raw`\documentclass{article}
\begin{document}
Hello
\end{document}`,
  String.raw`\cfrac[l]{1}{12345}`,
  String.raw`\underbrace{a+b+c}_{n}`,
  String.raw`\begin{array}{l|r}a&wide\\long&b\end{array}`,
  String.raw`\begin{aligned}a&=b+c\\&=d\end{aligned}`,
  String.raw`\frac{a_1+b_1}{c_1+d_1}`,
  String.raw`\frac{a_1+b_1}{c_1+d_1}+\frac{a_`,
  String.raw`\frac{a_1+b_1}{c_1+d_1}+\frac{a_2+b_2}{c_2+d_2}`,
  String.raw`x^2 + \frac{1}{`,
  String.raw`x^2 + \unsupported{x}`,
  String.raw`\text{Start a very long formula with enough content to overflow Finish}`,
  String.raw`x=\sqrt{\frac{1}{2}}`,
  String.raw`\text{中文}=x`,
  String.raw`\frac{\text{中文}}{abcd}=x`,
]

const textbook = [
  String.raw`e^{i\pi} + 1 = 0`,
  String.raw`\int_0^\infty e^{-x^2}\,dx = \frac{\sqrt{\pi}}{2}`,
  String.raw`\lim_{x \to 0} \frac{\sin x}{x} = 1`,
  String.raw`f(x) = \sum_{n=0}^{\infty} \frac{f^{(n)}(a)}{n!}(x-a)^n`,
  String.raw`\nabla \times \vec{E} = -\frac{\partial \vec{B}}{\partial t}`,
  String.raw`\hat{x} + \bar{y} + \tilde{z} + \dot{a} + \ddot{b} + \"#;
