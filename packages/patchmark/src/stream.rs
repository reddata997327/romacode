//! Rust counterpart of the TypeScript module `romacode/packages/patchmark/src/stream.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { BlockParser, BNode, splitTableRow } from "./blocks"
//   import { applyTailHeal, computeTailHeal, type TailHeal } from "./heal"
//   import { renderBlockKindToHtml } from "./html"
//   import { parseInlines, type ReferenceDef, type RefMap } from "./inline"
//   import type {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ).
pub fn splitPendingMarker(_text: String) {
    // visible: string; held: string
}
#[derive(Debug, Clone, Default)]
pub struct PatchmarkStream {
}

impl PatchmarkStream {
}
// Original TypeScript signature (returns PatchmarkStream).
pub fn createMarkdownStream(_options: StreamOptions) {
    // return new PatchmarkStream(options)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * If the last line holds only a bare block opener (`-`, `*`, `+`, `##`, `12.`, `>`, ```` ``` ````, `$$`), hold that
 * line back until its first content character or newline arrives. Prevents 1-frame paragraph-to-heading/list pops.
 */
 {
  const lastNl = text.lastIndexOf("\n")
  const lineStart = lastNl + 1
  const tailLine = text.slice(lineStart)
  if (!tailLine || tailLine.length > 12) return { visible: text, held: "" }

  const trimmed = tailLine.trim()
  if (!trimmed) return { visible: text, held: "" }

  const first = trimmed.charCodeAt(0)
  if (
    first === 0x23 /* # */ ||
    first === 0x60 /* ` */ ||
    first === 0x7e /* ~ */ ||
    first === 0x2d /* - */ ||
    first === 0x2a /* * */ ||
    first === 0x5f /* _ */ ||
    first === 0x24 /* $ */ ||
    first === 0x3d /* = */
  ) {
    let allSame = true
    for (let i = 1; i < trimmed.length; i++) {
      if (trimmed.charCodeAt(i) !== first) {
        allSame = false
        break
      }
    }
    if (allSame) {
      const maxHold = first === 0x23 ? 6 : first === 0x60 || first === 0x7e ? 3 : 2
      if (trimmed.length <= maxHold) return { visible: text.slice(0, lineStart), held: tailLine }
    }
  }

  if (trimmed === "+" || trimmed === "•" || trimmed === ">" || trimmed === "\\[") {
    return { visible: text.slice(0, lineStart), held: tailLine }
  }

  let d = 0
  while (d < trimmed.length && trimmed.charCodeAt(d) >= 0x30 && trimmed.charCodeAt(d) <= 0x39) d++
  if (d > 0) {
    const rest = trimmed.slice(d)
    if (rest === "" || rest === "." || rest === ")") return { visible: text.slice(0, lineStart), held: tailLine }
  }

  return { visible: text, held: "" }
}

// A partial line that is only `-`/`=` (with optional surrounding spaces) would turn the paragraph above into a
// setext heading for a frame, before it grows into a list item or thematic break. Always hold it.
const RE_SETEXT_CANDIDATE = /^[ \t]*(?:-+|=+)[ \t]*$/

interface Converted {
  kind: BlockKind | null
  used: Set<string>
  unresolved: Set<string>
}

interface ConvertContext {
  refmap: RefMap
  /** whether results for persistent (non-forked) closed nodes may be cached */
  cacheable: boolean
  /** true when converting a block in the active streaming tail */
  inTail: boolean
  /** true when converting the last tail unit and the input ends with a non-empty partial line (no trailing `\n`) */
  partialLine: boolean
  healTarget: BNode | null
  heal: TailHeal | null
  used: Set<string>
  unresolved: Set<string>
}

interface SettledMeta {
  docIndex: number
  lastIndex: number
  unresolved: Set<string>
}

type ResolvedStreamOptions = Required<StreamOptions>

ivate tailRaw: { startLine: number; upTo: number; text: string } | null = null
  private finished = false
  private blocks: MarkdownBlock[] = []
  private settledCount = 0
  private settledNodes = 0
  private settledMeta: SettledMeta[] = []
  private waiting = new Map<string, Set<number>>()
  private refsSeen = 0
  private provisionalRefs: string[] = []
  private nextId = 0
  private cache = new WeakMap<BNode, { version: number; result: Converted }>()
  private itemCache = new WeakMap<BNode, { version: number; item: ListItemNode; used: Set<string>; unresolved: Set<string> }>()
  private disallowMath = new Set<number>()

  constructor(options: StreamOptions = {}) {
    this.options = {
      gfm: options.gfm ?? true,
      math: options.math ?? true,
      heal: options.heal ?? true,
      holdPendingMarkers: options.holdPendingMarkers ?? true,
      settleOnComplete: options.settleOnComplete ?? true,
      groupHtmlBlocks: options.groupHtmlBlocks ?? false,
      renderHtml: options.renderHtml ?? false,
    }
    this.resetState()
  }

  private resetState() {
    this.text = ""
    this.disallowMath = new Set()
    this.parser = new BlockParser({ gfm: this.options.gfm, math: this.options.math }, this.disallowMath)
    this.fed = 0
    this.partial = ""
    this.lineStarts = []
    this.lines = []
    this.lineRaw = []
    this.tailRaw = null
    this.finished = false
    this.blocks = []
    this.settledCount = 0
    this.settledNodes = 0
    this.settledMeta = []
    this.waiting = new Map()
    this.refsSeen = 0
    this.provisionalRefs = []
    this.cache = new WeakMap()
    this.itemCache = new WeakMap()
  }

  /** Reset the stream to empty state */
  reset(): void {
    this.resetState()
    this.nextId = 0
  }

  getBlocks(): ReadonlyArray<MarkdownBlock> {
    return this.blocks
  }

  getText(): string {
    return this.text
  }

  /** Append a streaming delta chunk */
  append(delta: string): StreamFrame {
    if (!delta) return this.emptyFrame()
    if (this.finished) return this.update(this.text + delta, { streaming: true })
    this.text += delta
    this.partial += delta
    return this.step(true)
  }

  /** Finalize the stream: flush held markers and settle every block */
  finalize(): StreamFrame {
    return this.update(this.text, { streaming: false })
  }

  /** Declarative update: prefix appends are incremental; anything else re-parses and patches the difference */
  update(text: string, opts: { streaming?: boolean } = {}): StreamFrame {
    const streaming = opts.streaming ?? true
    if (this.finished || !text.startsWith(this.text)) {
      if (this.finished && text === this.text) return this.emptyFrame()
      return this.rebuild(text, streaming)
    }
    if (text.length === this.text.length && streaming && this.blocks.length > 0) return this.emptyFrame()
    this.partial += text.slice(this.text.length)
    this.text = text
    return this.step(streaming)
  }

  private emptyFrame(): StreamFrame {
    return {
      text: this.text,
      settledOffset: this.settledOffset(),
      blocks: this.blocks,
      patches: [],
      heldMarker: "",
      charsScanned: 0,
    }
  }

  private settledOffset(): number {
    if (this.settledCount === 0) return 0
    return this.blocks[this.settledCount - 1]!.end
  }

  private rebuild(text: string, streaming: boolean): StreamFrame {
    const"#;
