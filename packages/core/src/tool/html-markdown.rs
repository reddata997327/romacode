//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/html-markdown.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Parser } from "htmlparser2"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const MAX_MARKDOWN_BYTES_SOURCE: &str = r#"5 * 1024 * 1024"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub fn convertHTMLToMarkdown(_html: String) {
    // const output: Chunk[] = []
    //   const stack: Frame[] = []
    //   const encoder = new TextEncoder()
    //   let pendingSpace = false
    //   let pendingIndent = ""
    //   let last = ""
    //   let quoteDepth = 0
    //   let needsQuotePrefix = false
    //   let blockCount = 0
    //   let depth = 0
    //   let stopped = false
    //   let outputBytes = 0
    //   let activeCode: NonNullable<Frame["code"]> | undefined
    //   let activeLink: Frame["link"] | undefined
    //   let linkOpen = false
    //   let activeMarker: Frame["marker"] | undefined
    //   let activeList: Frame["list"] | undefined
    //   let activeItem: Frame["item"] | undefined
    //   let activeTable: NonNullable<Frame["table"]> | undefined
    //   let activeCell: Frame["cell"] | undefined
    //   let tableDepth = 0
    //   let fallbackSuppressedDepth = 0
    //   let fallbackOmittedDepth = 0
    //   let activeDetails: Frame["details"] | undefined
    //
    //   const sliceBytes = (value: string, bytes: number) => {
    //     if (encoder.encode(value).byteLength <= bytes) return value
    //     const characters = Array.from(value)
    //     let low = 0
    //     let high = characters.length
    //     while (low < high) {
    //       const middle = Math.ceil((low + high) / 2)
    //       if (encoder.encode(characters.slice(0, middle).join("")).byteLength <= bytes) low = middle
    //       else high = middle - 1
    //     }
    //     return characters.slice(0, low).join("")
    //   }
    //   const append = (value: string, content = false) => {
    //     const limit = content ? CONTENT_BYTES : MAX_MARKDOWN_BYTES
    //     if (!value || outputBytes >= limit) return
    //     const bytes = encoder.encode(value)
    //     const remaining = limit - outputBytes
    //     const next = bytes.byteLength <= remaining ? value : sliceBytes(value, remaining)
    //     output.push(next)
    //     outputBytes += bytes.byteLength <= remaining ? bytes.byteLength : encoder.encode(next).byteLength
    //     last = next.at(-1) ?? last
    //   }
    //   const appendRaw = (value: string) => {
    //     const before = output.length
    //     append(value)
    //     if (output.length > before) output[output.length - 1] = { raw: output[output.length - 1] as string }
    //   }
    //   const take = (start: number) => {
    //     const chunks = output.splice(start)
    //     const value = chunks.map((chunk) => (typeof chunk === "string" ? chunk : chunk.raw)).join("")
    //     outputBytes -= encoder.encode(value).byteLength
    //     return value
    //   }
    //   const quotePrefix = () => "> ".repeat(Math.min(8, quoteDepth))
    //   const prefixQuote = () => {
    // // ... (truncated 128 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const omitted = new Set(["script", "style", "noscript", "iframe", "object", "embed", "meta", "link", "template"])
const blocks = new Set([
  "address",
  "article",
  "aside",
  "details",
  "dialog",
  "div",
  "dl",
  "fieldset",
  "figcaption",
  "figure",
  "footer",
  "form",
  "header",
  "main",
  "nav",
  "p",
  "section",
  "summary",
])

type Frame = {
  suppressed: boolean
  link?: { href: string; title?: string }
  suspendedLink?: Frame["link"]
  marker?: { index: number; block: number; leadingSpace?: boolean; previous?: Frame["marker"] }
  code?: { inline: boolean; text: string; language?: string }
  linkCode?: NonNullable<Frame["code"]>
  resumedCode?: NonNullable<Frame["code"]>
  list?: { ordered: boolean; next: number; previous?: Frame["list"] }
  item?: { indent: string; previous?: Frame["item"] }
  table?: {
    start: number
    rows: string[][]
    row?: string[]
    caption?: string
    fallback: boolean
    previous?: Frame["table"]
  }
  cell?: { start: number }
  caption?: { start: number }
  details?: { open: boolean; summary: boolean; previous?: Frame["details"] }
}

type Chunk = string | { raw: string }

const CONTENT_BYTES = MAX_MARKDOWN_BYTES - 64 * 1024

;) {
      const candidate = `${prefix}${payload}${payload.endsWith("\n") ? "" : "\n"}${fence}`
      const value = quote ? candidate.replace(/^/gm, quote) : candidate
      const valueBytes = encoder.encode(value).byteLength
      if (outputBytes + valueBytes <= CONTENT_BYTES) {
        appendRaw(value)
        block()
        return
      }
      // No amount of trimming can make the empty fenced block fit.
      if (!payload) return
      const excess = valueBytes - Math.max(0, CONTENT_BYTES - outputBytes)
      payload = sliceBytes(payload, Math.max(0, encoder.encode(payload).byteLength - Math.ceil(excess)))
    }
  }

  const parser = new Parser({
    onopentag(name, attributes) {
      depth++
      if (depth > 10_000) {
        if (stack.at(-1)?.suppressed) {
          const visibleParent = stack.findLastIndex((frame) => !frame.suppressed)
          fallbackSuppressedDepth = visibleParent + 2
        }
        activeCode = undefined
        stopped = true
      }
      if (stopped) {
        if (omitted.has(name)) fallbackOmittedDepth++
        else pendingSpace = true
        return
      }
      const suppressed = (stack.at(-1)?.suppressed ?? false) || omitted.has(name)
      const frame: Frame = { suppressed }
      const hidden = "hidden" in attributes || attributes["aria-hidden"]?.toLowerCase() === "true" || name === "head"
      const details = activeDetails
      if (hidden || (details && !details.open && !details.summary && name !== "summary")) frame.suppressed = true
      stack.push(frame)
      if (frame.suppressed) return

      if (activeCode && !activeCode.inline) {
        if (name === "br") activeCode.text += "\n"
        if (name === "code" && attributes.class)
          activeCode.language = attributes.class.match(/(?:language-|lang-)([^\s]+)/)?.[1]
        return
      }
      if (name === "details") {
        frame.details = { open: "open" in attributes, summary: false, previous: activeDetails }
        activeDetails = frame.details
        block()
        return
      }
      if (name === "summary") {
        if (details) details.summary = true
        block()
        return
      }
      if (name === "pre") {
        suspendLink(frame)
        frame.code = { inline: false, text: "" }
        activeCode = frame.code
        return
      }
      if (name === "code") {
        if (activeCode?.inline) return
        frame.code = { inline: true, text: "" }
        activeCode = frame.code
        return
      }
      if (/^h[1-6]$/.test(name)) {
        block()
        inline(`${"#".repeat(Number(name[1]))} `)
        return
      }
      if (blocks.has(name)) {
        suspendLink(frame)
        if (name === "p" && last === " ") return
        block()
        return
      }
      if (name === "br") {
        pendingSpace = false
        inline("  \n")
        needsQuotePrefix = quoteDepth > 0
        return
      }
      if (name === "hr") {
        block()
        inline("---")
        block()
        return
      }
      const marker = inlineMarker(name)
      if (marker) {
        inline(marker, true)
        frame.marker = { index: output.length - 1, block: blockCount, previous: activeMarker }
        activeMarker = frame.marker
        return
      }
      if (name === "a") {
        if (activeLink && activeCode?.inline) {
          const parent = stack.findLast(
            (candidate) => candidate.link === activeLink && candidate.linkCode === activeCode,
          )
          if (parent) {
            finishCode(activeCode)
            if (linkOpen) closeLink(activeLink)
            activeCode = parent.resumedCode
            parent.link = undefined
            parent.linkCode = undefined
            activeLink = undefined
            linkOpen = false
          }
        }
        if (activeCode?.inline) {
          frame.resumedCode = activeCode
          if (activeCode.text) finishCode(activeCode)
          activeCode.text = ""
          activeCode = undefined
          frame.link = { href: attributes.href ?? "", title: attributes.title }
          activeLink = frame.link
          linkOpen = true
          inline("[", true)
          frame.linkCode = { inline: true, text: "" }
          activeCode = frame.linkCode
          return
        }
        if (activeLink) {
          if (linkOpen) closeLink(activeLink)
          const parent = stack.findLast((candidate) => candidate.link === activeLink)
          if (parent) parent.link = undefined
          activeLink = undefined
          linkOpen = false
        }
        frame.link = { href: attributes.href ?? "", title: attributes.title }
        activeLink = frame.link
        linkOpen = true
        return inline("[", true)
      }
      if (name === "img") {
        const alt = (attributes.alt ?? "").replace(/([\\\]])/g, "\\"#;
