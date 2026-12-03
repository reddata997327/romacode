//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/test/markdown.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { afterAll, afterEach, beforeAll, expect, test } from "bun:test"
//   import { mkdir } from "node:fs/promises"
//   import { tmpdir } from "node:os"
//   import { join } from "node:path"
//   import { CodeRenderable, MarkdownRenderable, RGBA, SyntaxStyle, TextRenderable, TreeSitterClient } from "@opentui/core"
//   import { createTestRenderer } from "@opentui/core/testing"
//   import { createMermaidMarkdownRenderer } from "../markdown.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"let syntaxStyle: SyntaxStyle
let treeSitterClient: TreeSitterClient
let renderer: Awaited<ReturnType<typeof createTestRenderer>>["renderer"]

beforeAll(async () => {
  const dataPath = join(tmpdir(), "mermaid-markdown-test-data")
  await mkdir(dataPath, { recursive: true })
  treeSitterClient = new TreeSitterClient({ dataPath })
  await treeSitterClient.initialize()
})

afterAll(async () => {
  await treeSitterClient.destroy()
})

afterEach(async () => {
  renderer?.destroy()
  await renderer?.closed
  syntaxStyle?.destroy()
})

async function setup(options: Parameters<typeof createTestRenderer>[0]) {
  const output = await createTestRenderer(options)
  renderer = output.renderer
  syntaxStyle = SyntaxStyle.fromStyles({ default: { fg: RGBA.fromValues(1, 1, 1, 1) } }, renderer.nativeScene)
  return output
}

async function renderMarkdown(
  markdown: MarkdownRenderable,
  renderOnce: () => Promise<void>,
  timeoutMs = 2_000,
): Promise<void> {
  const hasPendingHighlights = (): boolean => {
    const children = [...markdown.getChildren()]
    while (children.length > 0) {
      const child = children.pop()!
      if (child instanceof CodeRenderable && child.isHighlighting) return true
      children.push(...child.getChildren())
    }
    return false
  }

  const startedAt = Date.now()
  await renderOnce()
  while (hasPendingHighlights() && Date.now() - startedAt < timeoutMs) {
    await Bun.sleep(10)
    await renderOnce()
  }
  if (hasPendingHighlights()) throw new Error("Timed out waiting for Markdown highlights")
  await renderOnce()
}

test("renders a Mermaid flowchart fence inside MarkdownRenderable", async () => {
  const testRenderer = await setup({ width: 80, height: 14 })
  const { renderOnce, captureCharFrame } = testRenderer
  const markdown = new MarkdownRenderable(renderer, {
    id: "markdown-mermaid",
    content: `\`\`\`mermaid
flowchart LR
  A[Start] --> B[Done]
\`\`\``,
    syntaxStyle,
    treeSitterClient,
    renderBlock: createMermaidMarkdownRenderer(renderer),
  })

  renderer.root.add(markdown)
  await renderMarkdown(markdown, renderOnce)

  const frame = captureCharFrame()
  expect(frame).toContain("Start")
  expect(frame).toContain("Done")
  expect(frame).not.toContain("flowchart LR")
  expect(markdown.getChildren()[0]?.marginTop).toBe(1)
})

test("uses compact terminal spacing for Mermaid diagrams by default", async () => {
  const testRenderer = await setup({ width: 80, height: 40 })
  const markdown = new MarkdownRenderable(renderer, {
    id: "markdown-compact-mermaid",
    content: `\`\`\`mermaid
flowchart TD
  repo[Organization profile repo] --> build[Build]
  build --> worker[Isolated organization Worker]
  worker --> sessions[SessionDOs]
  sessions --> romacode[Romacode + native plugins]
  romacode --> modal[Modal workspaces]
\`\`\``,
    syntaxStyle,
    renderBlock: createMermaidMarkdownRenderer(renderer),
  })

  renderer.root.add(markdown)
  await renderMarkdown(markdown, testRenderer.renderOnce)

  expect(markdown.getChildren()[0]?.height).toBe(28)
})

test("recognizes normalized Mermaid fence info strings", async () => {
  const testRenderer = await setup({ width: 80, height: 14 })
  const { renderOnce, captureCharFrame } = testRenderer
  const markdown = new MarkdownRenderable(renderer, {
    id: "markdown-normalized-mermaid",
    content: `\`\`\`MERMAID title=checkout
flowchart LR
  A[Start] --> B[Done]
\`\`\``,
    syntaxStyle,
    treeSitterClient,
    renderBlock: createMermaidMarkdownRenderer(renderer),
  })

  renderer.root.add(markdown)
  await renderMarkdown(markdown, renderOnce)

  const frame = captureCharFrame()
  expect(frame).toContain("Start")
  expect(frame).not.toContain("flowchart LR")
})

test("keeps surrounding Markdown content visible around a Mermaid diagram", async () => {
  const testRenderer = await setup({ width: 80, height: 14 })
  const { renderOnce, captureCharFrame } = testRenderer
  const markdown = new MarkdownRenderable(renderer, {
    id: "markdown-with-mermaid",
    content: `Before

\`\`\`mermaid
flowchart LR
  A[Start] --> B[Done]
\`\`\`

After`,
    syntaxStyle,
    treeSitterClient,
    renderBlock: createMermaidMarkdownRenderer(renderer),
  })

  renderer.root.add(markdown)
  await renderMarkdown(markdown, renderOnce)

  const frame = captureCharFrame()
  expect(frame).toContain("Before")
  expect(frame).toContain("Start")
  expect(frame).toContain("Done")
  expect(frame).toContain("After")
})

test("renders an incomplete Mermaid fence as ordinary code", async () => {
  const testRenderer = await setup({ width: 80, height: 10 })
  const { renderOnce, captureCharFrame } = testRenderer
  const markdown = new MarkdownRenderable(renderer, {
    id: "markdown-incomplete-mermaid",
    content: `\`\`\`mermaid
flowchart LR
  A -->
\`\`\``,
    syntaxStyle,
    treeSitterClient,
    renderBlock: createMermaidMarkdownRenderer(renderer),
  })

  renderer.root.add(markdown)
  await renderMarkdown(markdown, renderOnce)

  expect(captureCharFrame()).toContain("flowchart LR")
})

test("keeps the last valid Mermaid diagram while a fence is streaming", async () => {
  const testRenderer = await setup({ width: 80, height: 12 })
  const markdown = new MarkdownRenderable(renderer, {
    id: "markdown-streaming-mermaid",
    content: `\`\`\`mermaid
flowchart LR
  A[Stable] --> B[Previous]
\`\`\``,
    syntaxStyle,
    streaming: true,
    renderBlock: createMermaidMarkdownRenderer(renderer),
  })

  renderer.root.add(markdown)
  await renderMarkdown(markdown, testRenderer.renderOnce)
  expect(testRenderer.captureCharFrame()).toContain("Previous")

  markdown.content = `\`\`\`mermaid
flowchart LR
  A[Stable] --> B[Previous]
  B -->
\`\`\``
  await renderMarkdown(markdown, testRenderer.renderOnce)
  expect(testRenderer.captureCharFrame()).toContain("Previous")
  expect(testRenderer.captureCharFrame()).not.toContain("flowchart LR")

  markdown.content = `\`\`\`mermaid
flowchart LR
  A[Stable] --> B[Previous]
  B --> C[Current]
\`\`\"#;
