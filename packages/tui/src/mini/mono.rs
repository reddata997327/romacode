//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/mono.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const monoMarkdownTableOptions_SOURCE: &str = r#"{
  style: "columns" as const,
  widthMode: "content" as const,
  borders: false,
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn monoMarkdownRenderable(_renderable: MarkdownRenderable) {
    // // Native code writes unhooked prose itself, so a hook keeps every paragraph and heading on the JavaScript path.
    //   renderable.inlineHook = (spans) => spans.map((span) => ({ ...span, text: monoText(span.text) }))
    //   monoRenderable(renderable)
}
pub fn monoSnapshot(_event: CliRendererExternalOutputEvent) {
    // event.snapshot.withBuffers((buffers) => {
    //     const chars = buffers.char
    //     for (let index = 0; index < chars.length; index += 1) {
    //       const point = chars[index]
    //       if (point <= 0x7f) continue
    //       const offset = index * 4
    //       event.snapshot.setCell(
    //         index % event.snapshot.width,
    //         Math.floor(index / event.snapshot.width),
    //         monoCell(point),
    //         RGBA.fromArray(buffers.fg.subarray(offset, offset + 4)),
    //         RGBA.fromArray(buffers.bg.subarray(offset, offset + 4)),
    //         buffers.attributes[index],
    //       )
    //     }
    //   })
}
// Original TypeScript signature (returns string).
pub fn monoPrefix(_value: String, _mono: bool) {
    // if (!mono) return value
    //   const point = value.codePointAt(0)
    //   if (point === undefined) return value
    //   const prefix = prefixes[point]
    //   if (!prefix) return value
    //   return prefix + value.slice(point > 0xffff ? 2 : 1)
}
// Original TypeScript signature (returns string).
pub fn monoToolText(_value: String, _mono: bool) {
    // const result = monoPrefix(value, mono)
    //   if (!mono) return result
    //   const separator = ` ${String.fromCodePoint(0xb7)} `
    //   const index = result.lastIndexOf(separator)
    //   if (index === -1) return result
    //   const head = result.slice(0, index)
    //   if (!head.includes(" completed") && head !== "patch" && !/^\d+ questions$/.test(head)) return result
    //   return result.slice(0, index) + " - " + result.slice(index + separator.length)
}
// Original TypeScript signature (returns string).
pub fn monoShortcut(_value: String, _mono: bool) {
    // if (!mono) return value
    //   return value
    //     .replaceAll(String.fromCodePoint(0x2192), "right")
    //     .replaceAll(String.fromCodePoint(0x2190), "left")
    //     .replaceAll(String.fromCodePoint(0x2191), "up")
    //     .replaceAll(String.fromCodePoint(0x2193), "down")
}
// Original TypeScript signature (returns string).
pub fn monoTruncate(_value: String, _width: f64, _mono: bool) {
    // if (!mono || value.length <= width) return value
    //   if (width <= 3) return ".".repeat(Math.max(0, width))
    //   return value.slice(0, width - 3) + "..."
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const prefixes: Record<number, string> = {
  0x2192: "->",
  0x2190: "<-",
  0x2731: "*",
  0x2699: "*",
  0x2716: "!",
  0x2717: "!",
  0x25c8: "*",
  0x25c9: "*",
  0x27f3: "*",
}

const markdown: Record<number, string> = {
  ...prefixes,
  0x00a0: " ",
  0x00b7: "-",
  0x2010: "-",
  0x2011: "-",
  0x2012: "-",
  0x2013: "-",
  0x2014: "--",
  0x2018: "'",
  0x2019: "'",
  0x201c: '"',
  0x201d: '"',
  0x2022: "*",
  0x2026: "...",
  0x2191: "up",
  0x2193: "down",
  0x2610: "[ ]",
  0x2611: "[x]",
}

const asciiBorder: BorderCharacters = {
  topLeft: "+",
  topRight: "+",
  bottomLeft: "+",
  bottomRight: "+",
  horizontal: "-",
  vertical: "|",
  topT: "+",
  bottomT: "+",
  leftT: "+",
  rightT: "+",
  cross: "+",
}

const hooked = new WeakSet<Renderable>()



function monoRenderable(renderable: Renderable): void {
  if (hooked.has(renderable)) return
  hooked.add(renderable)
  // Markdown builds nested lists and tables without calling renderBlock.
  // Hook the actual tree so future descendants are transformed before layout.
  const add = renderable.add.bind(renderable)
  renderable.add = (child, index) => {
    if (child instanceof Renderable) monoRenderable(child)
    return add(child, index)
  }

  if (renderable instanceof BoxRenderable) renderable.customBorderChars = asciiBorder
  if (renderable instanceof CodeRenderable) monoCode(renderable)
  if (renderable instanceof TextRenderable) monoTextContent(renderable)
  if (renderable instanceof TextTableRenderable) monoTable(renderable)
  renderable.getChildren().forEach(monoRenderable)
}

function monoCode(renderable: CodeRenderable): void {
  const onChunks = renderable.onChunks
  renderable.onChunks = async (chunks, context) => monoChunks((await onChunks?.(chunks, context)) ?? chunks)
  renderable.treeSitterClient = monoTreeSitter(renderable.treeSitterClient)
  // Streaming markdown writes the preview buffer here, skipping the setters below.
  const updateStreamingPreview = renderable.updateStreamingPreview.bind(renderable)
  renderable.updateStreamingPreview = (content, initialStyledText) => {
    updateStreamingPreview(content, monoStyledText(initialStyledText))
  }

  const initialDescriptor = Object.getOwnPropertyDescriptor(CodeRenderable.prototype, "initialStyledText")
  const contentDescriptor = Object.getOwnPropertyDescriptor(CodeRenderable.prototype, "content")
  if (!initialDescriptor?.set || !contentDescriptor?.get || !contentDescriptor.set) return
  const initialSetter = initialDescriptor.set.bind(renderable)
  const contentGetter = contentDescriptor.get.bind(renderable)
  const contentSetter = contentDescriptor.set.bind(renderable)
  // oxlint-disable-next-line no-restricted-globals -- OpenTUI does not expose its eager styled-text cache publicly.
  const initial = Reflect.get(renderable, "_initialStyledText")
  Object.defineProperty(renderable, "initialStyledText", {
    configurable: true,
    set(value: StyledText | undefined) {
      initialSetter(value ? monoStyledText(value) : value)
    },
  })
  Object.defineProperty(renderable, "content", {
    configurable: true,
    get: contentGetter,
    set(value: string) {
      // oxlint-disable-next-line no-restricted-globals -- OpenTUI does not expose its eager styled-text cache publicly.
      if (renderable.filetype !== "markdown" || !isStyledText(Reflect.get(renderable, "_initialStyledText"))) {
        renderable.drawUnstyledText = true
        renderable.initialStyledText = stringToStyledText(value)
      }
      contentSetter(renderable.filetype === "markdown" ? value : monoText(value))
    },
  })

  if (isStyledText(initial)) {
    renderable.initialStyledText = initial
  } else {
    renderable.drawUnstyledText = true
    renderable.initialStyledText = stringToStyledText(renderable.content)
  }
  if (!renderable.drawUnstyledText) return

  // Refresh the eager buffer with the transformed initial text. Highlighted
  // chunks continue through onChunks without changing the Markdown source.
  const content = renderable.content
  renderable.content = ""
  renderable.content = content
}

function monoTreeSitter(client: TreeSitterClient): TreeSitterClient {
  return new Proxy(client, {
    get(target, property) {
      // oxlint-disable-next-line no-restricted-globals -- Proxy forwarding requires receiver-aware property access.
      if (property !== "highlightOnce") return Reflect.get(target, property, target)
      // Keep parser failures on the chunk path instead of OpenTUI's raw-text fallback.
      return (...args: Parameters<TreeSitterClient["highlightOnce"]>) =>
        target.highlightOnce(...args).catch(() => ({ highlights: [] }))
    },
  })
}

// List markers and HTML blocks get their text after they are added.
function monoTextContent(renderable: TextRenderable): void {
  let proto: object | null = Object.getPrototypeOf(renderable)
  let descriptor: PropertyDescriptor | undefined
  while (proto && !(descriptor = Object.getOwnPropertyDescriptor(proto, "content")))
    proto = Object.getPrototypeOf(proto)
  if (!descriptor?.get || !descriptor.set) return
  const content = renderable.content
  Object.defineProperty(renderable, "content", {
    configurable: true,
    get: () => descriptor.get!.call(renderable),
    set: (value: TextRenderable["content"] | string) =>
      descriptor.set!.call(renderable, typeof value === "string" ? monoText(value) : monoStyledText(value)),
  })
  renderable.content = content
}

function monoTable(renderable: TextTableRenderable): void {
  const descriptor = Object.getOwnPropertyDescriptor(TextTableRenderable.prototype, "content")
  if (!descriptor?.get || !descriptor.set) return
  const cells = new WeakMap<StyledText["chunks"], StyledText["chunks"]>()
  const content = renderable.content
  Object.defineProperty(renderable, "content", {
    configurable: true,
    get: () => descriptor.get!.call(renderable),
    set: (value: TextTableRenderable["content"]) => {
      descriptor.set!.call(
        renderable,
        valu"#;
