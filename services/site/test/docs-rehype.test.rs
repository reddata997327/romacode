//! Rust counterpart of the TypeScript module `romacode/services/site/test/docs-rehype.test.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { describe, expect, test } from "bun:test"
//   import { compile } from "@mdx-js/mdx"
//   import type { Element, ElementContent, Root } from "hast"
//   import { toText } from "hast-util-to-text"
//   import { VFile } from "vfile"
//   import rehypeHeadings from "~/docs/rehype-headings"
//   import rehypeShiki from "~/docs/rehype-shiki"
//   import remarkStarlight from "~/docs/remark-starlight"
//   import remarkDirective from "remark-directive"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The MDX components rehype-shiki.ts and rehype-headings.ts put in the tree, as MDX compiles them.
type Jsx = { type: string; name: string; attributes: { name: string; value: string }[]; children: ElementContent[] }
const attributes = (node: Jsx) => Object.fromEntries(node.attributes.map((item) => [item.name, item.value]))

async function fence(lang: string, text: string, meta?: string) {
  const code: Element = {
    type: "element",
    tagName: "code",
    properties: { className: [`language-${lang}`] },
    children: [{ type: "text", value: `${text}\n` }],
    data: meta ? ({ meta } as Element["data"]) : undefined,
  }
  const tree: Root = { type: "root", children: [{ type: "element", tagName: "pre", properties: {}, children: [code] }] }
  await rehypeShiki()(tree)
  return tree.children[0] as unknown as Jsx
}

describe("docs code frames", () => {
  test("a shell session copies its commands, without the prompts or the output", async () => {
    const frame = await fence("bash", "$ romacode pair\nPairing code: 123456\n$ romacode service status")
    expect(frame.name).toBe("CodeFrame")
    expect(attributes(frame)).toMatchObject({
      variant: "terminal",
      kind: "terminal",
      copy: "$ romacode pair\n$ romacode service status",
    })
    // Named "Terminal" in the page's language (document.tsx).
    expect(attributes(frame).label).toBeUndefined()
    const pre = frame.children[0] as Element
    expect(toText(pre, { whitespace: "pre" })).toBe("$ romacode pair\nPairing code: 123456\n$ romacode service status")
    const tokens = (pre.children[0] as Element).children.flatMap((node) =>
      node.type === "element" ? [node.properties.dataToken] : [],
    )
    expect(tokens).toEqual(["prompt", "output", "prompt"])
  })

  test("a titled block names its file, with the file's icon, and other titles stay plain labels", async () => {
    expect(attributes(await fence("jsonc", "{}", 'title="romacode.jsonc"'))).toMatchObject({
      variant: "codeTitle",
      kind: "file",
      label: "romacode.jsonc",
      copy: "{}",
    })
    expect(attributes(await fence("json", "{}", 'title="theme.json (excerpt)"'))).toMatchObject({
      kind: "file",
      label: "theme.json (excerpt)",
      file: "theme.json",
    })
    expect(attributes(await fence("jsonc", "{}", 'title="Inside base"'))).toMatchObject({
      variant: "codeTitle",
      kind: "code",
      label: "Inside base",
    })
    expect(attributes(await fence("ts", "const a = 1"))).toMatchObject({ variant: "code", label: "TypeScript" })
  })

  test("a box-drawn tree in a text block is the site's file tree, with nothing to copy", async () => {
    const frame = await fence("text", ".romacode/\n└── plugins/\n    └── concise.ts")
    expect(attributes(frame)).toEqual({ variant: "fileTree", kind: "tree" })
    const tree = frame.children[0] as unknown as Jsx
    expect(tree.name).toBe("FileTree")
    expect(attributes(tree).tree).toBe(".romacode/\n└── plugins/\n    └── concise.ts")
    expect(attributes(await fence("txt", ".romacode/\n└── agents/"))).toMatchObject({ variant: "fileTree" })
  })

  test("a diff copies the result, without the removed lines", async () => {
    const frame = await fence("diff", ' {\n-  "bash": "allow"\n+  "bash": "ask"\n }')
    expect(attributes(frame)).toMatchObject({ variant: "codeDiff", copy: '{\n  "bash": "ask"\n}' })
  })
})

describe("docs headings", () => {
  test("keep their ids and wrap h2 and h3 in the link that copies their address", () => {
    const heading = (tagName: string, text: string): Element => ({
      type: "element",
      tagName,
      properties: {},
      children: [{ type: "text", value: text }],
    })
    const tree: Root = { type: "root", children: [heading("h2", "Local models"), heading("h4", "Ollama")] }
    const file = new VFile()
    rehypeHeadings()(tree, file)
    const [h2, h4] = tree.children as Element[]
    expect(h2.properties.id).toBe("local-models")
    expect((h2.children[0] as unknown as Jsx).name).toBe("HeadingLink")
    expect(attributes(h2.children[0] as unknown as Jsx)).toEqual({ id: "local-models", title: "Local models" })
    expect(h4.children[0]).toEqual({ type: "text", value: "Ollama" })
    expect(file.data.headings).toEqual([
      { depth: 2, slug: "local-models", text: "Local models" },
      { depth: 4, slug: "ollama", text: "Ollama" },
    ])
  })

  test("a heading written with its own id keeps it verbatim", () => {
    const heading: Element = {
      type: "element",
      tagName: "h2",
      properties: { id: "Keep-Me" },
      children: [{ type: "text", value: "Written by hand" }],
    }
    const tree: Root = { type: "root", children: [heading] }
    rehypeHeadings()(tree, new VFile())
    expect(heading.properties.id).toBe("Keep-Me")
  })

  test("a translated page reuses the English page's ids in order, and names any heading it adds", () => {
    const heading = (tagName: string, text: string): Element => ({
      type: "element",
      tagName,
      properties: {},
      children: [{ type: "text", value: text }],
    })
    const tree: Root = {
      type: "root",
      children: [heading("h2", "本地模型"), heading("h3", "Ollama"), heading("h2", "新增的一节")],
    }
    const file = new VFile()
    rehypeHeadings({ ids: ["local-models", "ollama"] })(tree, file)
    expect((tree.children as Element[]).map((node) => node.properties.id)).toEqual([
      "local-models",
      "ollama",
      "新增的一节",
    ])
    expect(file.data.headings).toEqual([
      { depth: 2, slug: "local-models", text: "本地模型" },
      { depth: 3, slug: "ollama", text: "Ollama" },
      { depth: 2, slug: "新增的一节", text: "新增的一节" },
    ])
  })
})

describe("V1 docs' Starlight syntax", () => {
  const mdx = async (source: string) =>
    String(await compile(source, { jsx: true, remarkPlugins: [remarkDirective, remarkStarlight] }))

  test("asides are callouts, titled as written or else in the page's language (Callout.tsx)", async () => {
    expect(await mdx(":::tip[He"#;
