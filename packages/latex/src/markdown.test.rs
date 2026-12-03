//! Rust counterpart of the TypeScript module `romacode/packages/latex/src/markdown.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterEach, expect, test } from "bun:test"
//   import {
//   import { createTestRenderer } from "@opentui/core/testing"
//   import { renderLatex } from "./render"
//   import { createLatexCodeBlockRenderer } from "./markdown"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const renderers: {
  renderer: Awaited<ReturnType<typeof createTestRenderer>>["renderer"]
  syntaxStyle: SyntaxStyle
}[] = []

afterEach(async () => {
  await Promise.all(
    renderers.splice(0).map(async (output) => {
      output.renderer.destroy()
      await output.renderer.closed
      output.syntaxStyle.destroy()
    }),
  )
})

async function setup(content: string, width = 80) {
  const output = await createTestRenderer({
    width,
    height: 24,
    remote: true,
  })
  const syntaxStyle = SyntaxStyle.fromStyles({ default: { fg: "#ffffff" } }, output.renderer.nativeScene)
  renderers.push({ renderer: output.renderer, syntaxStyle })
  const palette = { text: "#abcdef", subdued: "#667788" }
  const render = createLatexCodeBlockRenderer(output.renderer, () => palette)
  const markdown = new MarkdownRenderable(output.renderer, {
    content,
    syntaxStyle,
    streaming: true,
    renderBlock: createMarkdownCodeBlockRenderer({ latex: render, math: render }),
  })
  output.renderer.root.add(markdown)
  await output.renderOnce()
  return { ...output, markdown, palette }
}

test.each(["latex", "math", "tex", "LATEX title=example"])("renders a %s fence", async (language) => {
  const output = await setup(`\`\`\`${language}\n\\frac{1}{2}\n\`\`\``)
  const formula = output.markdown.getChildren()[0]?.getChildren()[0]
  expect(formula).toBeInstanceOf(TextRenderable)
  if (!(formula instanceof TextRenderable)) throw new Error("Expected a formula")
  expect(formula.height).toBe(3)
  expect(formula.chunks.find((chunk) => chunk.text === "1")?.fg?.equals(RGBA.fromHex("#abcdef"))).toBe(true)
  expect(output.captureCharFrame()).toContain("1")
  expect(output.captureCharFrame()).toContain("2")
  expect(output.captureCharFrame()).not.toContain("\\frac")
})

test.each([
  String.raw`\frac{1}{`,
  String.raw`\unsupported{x}`,
  String.raw`\cfrac[x]{1}{2}`,
  String.raw`\left\unknown x\right)`,
  String.raw`\begin{array}{p{2cm}}x\end{array}`,
  String.raw`\documentclass{article}
\begin{document}
Hello
\end{document}`,
])("preserves invalid or unsupported math as source: %s", async (source) => {
  const output = await setup(`\`\`\`latex\n${source}\n\`\`\``)
  const block = output.markdown.getChildren()[0]
  expect(block).toBeInstanceOf(CodeRenderable)
  if (!(block instanceof CodeRenderable)) throw new Error("Expected source fallback")
  expect(block.content).toBe(source)
})

test.each([
  String.raw`\sqrt[\frac{1}{2}]{x}`,
  String.raw`\left\|v\right\|`,
  String.raw`\left(A\rightarrow B\right)`,
  String.raw`\begin{aligned}a&=b+c\\&=d\end{aligned}`,
  String.raw`\displaylines{x=1\\y=2}`,
  String.raw`\cfrac[l]{1}{12345}`,
  String.raw`\underbrace{a+b+c}_{n}`,
  String.raw`\begin{array}{l|r}a&wide\\long&b\end{array}`,
])("renders structured math through the Markdown adapter: %s", async (source) => {
  const output = await setup(`\`\`\`latex\n${source}\n\`\`\``)
  expect(output.markdown.getChildren()[0]).toBeInstanceOf(ScrollBoxRenderable)
  expect(output.markdown.getChildren()[0]?.getChildren()[0]).toBeInstanceOf(TextRenderable)
  expect(output.captureCharFrame()).not.toContain("\\")
})

test("renders the next valid formula after an incomplete streaming prefix", async () => {
  const output = await setup("```latex\n\\frac{1}{")
  expect(output.markdown.getChildren()[0]).toBeInstanceOf(CodeRenderable)

  output.markdown.content += "2}"
  await output.renderOnce()
  expect(output.markdown.getChildren()[0]?.getChildren()[0]).toBeInstanceOf(TextRenderable)
  expect(output.captureCharFrame()).not.toContain("\\frac")

  output.markdown.content += "\n```"
  output.markdown.streaming = false
  await output.renderOnce()
  expect(output.markdown.getChildren()[0]?.getChildren()[0]).toBeInstanceOf(TextRenderable)
})

test("renders the final formula when the last text update is applied before completion", async () => {
  const output = await setup("```latex\n\\frac{1}{")
  output.markdown.content += "2}\n```"
  output.markdown.streaming = false
  await output.renderOnce()
  expect(output.markdown.getChildren().filter((child) => child instanceof ScrollBoxRenderable).length).toBe(1)
  expect(output.captureCharFrame()).not.toContain("\\frac")
})

test("retains the last valid Unicode formula while the next fraction is incomplete", async () => {
  const output = await setup("```latex\n\\frac{a_1+b_1}{c_1+d_1}")
  const previous = output.captureCharFrame()
  output.markdown.content += "+\\frac{a_"
  await output.renderOnce()
  expect(output.markdown.getChildren()[0]).toBeInstanceOf(ScrollBoxRenderable)
  expect(output.captureCharFrame()).toBe(previous)

  output.markdown.content += "2+b_2}{c_2+d_2}"
  await output.renderOnce()
  expect(output.captureCharFrame()).not.toBe(previous)
  expect(output.captureCharFrame()).not.toContain("\\frac")
})

test.each(["close", "stop"])("discards an incomplete preview when the stream ends: %s", async (end) => {
  const output = await setup("```latex\nx^2")
  output.markdown.content += " + \\frac{1}{"
  await output.renderOnce()
  expect(output.markdown.getChildren()[0]).toBeInstanceOf(ScrollBoxRenderable)

  // A closing fence counts once its line ends.
  if (end === "close") output.markdown.content += "\n```\n"
  if (end === "stop") output.markdown.streaming = false
  await output.renderOnce()
  expect(output.markdown.getChildren()[0]).toBeInstanceOf(CodeRenderable)
})

test("a closed fence that stops parsing shows its source after a rendered formula", async () => {
  const output = await setup("```math\n\\frac{")
  output.markdown.content += "1}{2}\n"
  await output.renderOnce()
  expect(output.markdown.getChildren()[0]).toBeInstanceOf(ScrollBoxRenderable)
  output.markdown.content += "\\badunknown\n```\n"
  output.markdown.streaming = false
  await output.renderOnce()
  const fallback = output.markdown.getChildren()[0]
  expect(fallback).toBeInstanceOf(CodeRenderable)
  expect(fallback!.isDestroyed).toBe(false)
  expect(output.captureCharFrame()).toContain("\\badunknown")
})

te"#;
