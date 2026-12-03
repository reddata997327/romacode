//! Rust counterpart of the TypeScript module `romacode/packages/patchmark/src/blocks.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { unescapeString } from "./entities"
//   import { CLOSETAG, OPENTAG, parseReference, type RefMap } from "./inline"
//   import type { TableAlign } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type BlockType = String /* | "document"
  | "block_quote"
  | "list"
  | "item"
  | "heading"
  | "thematic_break"
  | "code_block"
  | "html_block"
  | "paragraph"
  | "table"
  | "math_block" */; // original: type BlockType = | "document"
  | "block_quote"
  | "list"
  | "item"
  | "heading"
  | "thematic_break"
  | "code_block"
  | "html_block"
  | "paragraph"
  | "table"
  | "math_block"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListData {
    pub type: String /* "bullet" | "ordered" */,
    pub tight: bool,
    pub bulletChar: String /* string | null */,
    pub start: String /* number | null */,
    pub padding: f64,
    pub markerOffset: f64,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableMemo {
    pub version: f64,
    pub headers: String /* unknown[] | null */,
    pub rows: Vec<String>,
    pub rawRows: Vec<String>,
    pub used: String /* Set<string> */,
    pub unresolved: String /* Set<string> */,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListMemo {
    pub version: f64,
    pub items: Vec<String>,
    pub count: f64,
    pub used: String /* Set<string> */,
    pub unresolved: String /* Set<string> */,
    pub tightChecked: f64,
}
#[derive(Debug, Clone, Default)]
pub struct BNode {
}

impl BNode {
    pub fn new(_type: BlockType, _startLine: f64, _serial: f64) -> Self {
        Default::default()
    }

    // Original TypeScript signature (returns BNode | undefined).
    pub fn lastChild() {
        // lastChild(): BNode | undefined {
        //     return this.children[this.children.length - 1]
    }
    // Original TypeScript signature (returns BNode).
    pub fn shallowClone(_cloneChildren___true: String) {
        // shallowClone(cloneChildren = true): BNode {
        //     const copy = new BNode(this.type, this.startLine, this.serial)
        //     copy.parent = this.parent
        //     copy.children = cloneChildren ? this.children.slice() : []
        //     copy.open = this.open
        //     copy.endLine = this.endLine
        //     copy.content = this.content
        //     copy.level = this.level
        //     copy.listData = this.listData ? { ...this.listData } : null
        //     copy.isFenced = this.isFenced
        //     copy.fenceChar = this.fenceChar
        //     copy.fenceLength = this.fenceLength
        //     copy.fenceOffset = this.fenceOffset
        //     copy.info = this.info
        //     copy.literal = this.literal
        //     copy.htmlBlockType = this.htmlBlockType
        //     copy.defsOnly = this.defsOnly
        //     copy.align = this.align
        //     copy.header = this.header
        //     copy.rows = this.rows
        //     copy.tableMemo = this.tableMemo
        //     copy.listMemo = this.listMemo
        //     copy.mathDelimiter = this.mathDelimiter
        //     copy.mathClosed = this.mathClosed
        //     copy.mathLines = this.mathLines
        //     copy.fenceClosed = this.fenceClosed
        //     copy.lastLineCannotHeadTable = this.lastLineCannotHeadTable
        //     copy.forked = true
        //     return copy
    }
    // Original TypeScript signature (returns []
        copy.open = this.open
        copy.endLine = this.endLine
        copy.content = this.content
        copy.level = this.level
        copy.listData = this.listData ?).
    pub fn slice() {
        // slice() : []
        //     copy.open = this.open
        //     copy.endLine = this.endLine
        //     copy.content = this.content
        //     copy.level = this.level
        //     copy.listData = this.listData ? { ...this.listData
    }
}
// Original TypeScript signature (returns string[]).
pub fn splitTableRow(_line: String) {
    // let s = line.trim()
    //   if (s.startsWith("|")) s = s.slice(1)
    //   if (s.endsWith("|") && !isEscapedAt(s, s.length - 1)) s = s.slice(0, -1)
    //   const cells: string[] = []
    //   let start = 0
    //   for (let i = 0; i < s.length; i++) {
    //     const c = s.charCodeAt(i)
    //     if (c === 0x5c /* \ * /) {
    //       i++
    //       continue
    //     }
    //     if (c === 0x7c /* | * /) {
    //       cells.push(s.slice(start, i).trim())
    //       start = i + 1
    //     }
    //   }
    //   cells.push(s.slice(start).trim())
    //   return cells
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParserOptions {
    pub gfm: bool,
    pub math: bool,
}
#[derive(Debug, Clone, Default)]
pub struct BlockParser {
}

impl BlockParser {
    // Original TypeScript signature (returns BNode).
    pub fn newNode(_type: BlockType, _startLine: f64) {
        // newNode(type: BlockType, startLine: number): BNode {
        //     const node = new BNode(type, startLine, this.serialCounter.n++)
        //     if (type === "list") {
        //       node.listMemo = { version: -1, items: [], count: 0, used: new Set(), unresolved: new Set(), tightChecked: 0 }
        //     } else if (type === "table") {
        //       node.rows = []
        //       node.tableMemo = { version: -1, headers: null, rows: [], rawRows: [], used: new Set(), unresolved: new Set() }
        //     }
        //     if (this.forkMode) node.forked = true
        //     return node
    }
    // Original TypeScript signature (returns BlockParser).
    pub fn fork() {
        // fork(): BlockParser {
        //     const doc = this.doc.shallowClone(false)
        //     const f = new BlockParser(this.options, this.disallowMath, this.serialCounter, doc, this.refmap)
        //     f.lineNumber = this.lineNumber
        //     f.forkMode = true
        //     let src = this.doc
        //     let dst = doc
        //     while (src !== this.tip) {
        //       const child = src.lastChild!
        //       const copy = child.shallowClone(child.children.length > 0)
        //       copy.parent = dst
        //       if (dst === doc) doc.children = [copy]
        //       else dst.children[dst.children.length - 1] = copy
        //       src = child
        //       dst = copy
        //     }
        //     f.tip = dst
        //     f.oldtip = f.tip
        //     f.lastMatchedContainer = f.tip
        //     return f
    }
    pub fn addLine() {
        // addLine() {
        //     if (this.partiallyConsumedTab) {
        //       this.offset += 1
        //       const charsToTab = 4 - (this.column % 4)
        //       this.tip.content += " ".repeat(charsToTab)
        //     }
        //     this.tip.content += this.currentLine.slice(this.offset) + "\n"
    }
    // Original TypeScript signature (returns BNode).
    pub fn addChild(_tag: BlockType, _offset: f64) {
        // addChild(tag: BlockType, offset: number): BNode {
        //     while (!this.canContain(this.tip.type, tag)) {
        //       this.finalize(this.tip, this.lineNumber - 1)
        //     }
        //     void offset
        //     const newBlock = this.newNode(tag, this.lineNumber)
        //     newBlock.parent = this.tip
        //     this.tip.children.push(newBlock)
        //     this.tip = newBlock
        //     return newBlock
    }
    // Original TypeScript signature (returns boolean).
    pub fn canContain(_parent: BlockType, _child: BlockType) {
        // canContain(parent: BlockType, child: BlockType): boolean {
        //     switch (parent) {
        //       case "document":
        //       case "block_quote":
        //       case "item":
        //         return child !== "item"
        //       case "list":
        //         return child === "item"
        //       default:
        //         return false
        //     }
    }
    // Original TypeScript signature (returns boolean).
    pub fn acceptsLines(_t: BlockType) {
        // acceptsLines(t: BlockType): boolean {
        //     return t === "paragraph" || t === "code_block" || t === "html_block" || t === "table" || t === "math_block"
    }
    // Original TypeScript signature (returns ListData | null).
    pub fn parseListMarker(_container: BNode) {
        // parseListMarker(container: BNode): ListData | null {
        //     const rest = this.currentLine.slice(this.nextNonspace)
        //     let match: RegExpMatchArray | null
        //     const data: ListData = {
        //       type: "bullet",
        //       tight: true,
        //       bulletChar: null,
        //       start: null,
        //       delimiter: null,
        //       padding: 0,
        //       markerOffset: this.indent,
        //     }
        //     if (this.indent >= 4) return null
        //     if ((match = rest.match(reBulletListMarker))) {
        //       data.type = "bullet"
        //       data.bulletChar = match[0][0]!
        //     } else if ((match = rest.match(reOrderedListMarker)) && (container.type !== "paragraph" || match[1] === "1")) {
        //       data.type = "ordered"
        //       data.start = Number.parseInt(match[1]!, 10)
        //       data.delimiter = match[2]!
        //     } else {
        //       return null
        //     }
        //     let nextc = peek(this.currentLine, this.nextNonspace + match[0].length)
        //     if (!(nextc === -1 || nextc === C_TAB || nextc === C_SPACE)) return null
        //     if (container.type === "paragraph" && !reNonSpace.test(this.currentLine.slice(this.nextNonspace + match[0].length))) {
        //       return null
        //     }
        //     this.advanceNextNonspace()
        //     this.advanceOffset(match[0].length, true)
        //     const spacesStartCol = this.column
        //     const spacesStartOffset = this.offset
        //     do {
        //       this.advanceOffset(1, true)
        //       nextc = peek(this.currentLine, this.offset)
        //     } while (this.column - spacesStartCol < 5 && isSpaceOrTab(nextc))
        //     const blankItem = peek(this.currentLine, this.offset) === -1
        //     const spacesAfterMarker = this.column - spacesStartCol
        //     if (spacesAfterMarker >= 5 || spacesAfterMarker < 1 || blankItem) {
        //       data.padding = match[0].length + 1
        //       this.column = spacesStartCol
        //       this.offset = spacesStartOffset
        //       if (isSpaceOrTab(peek(this.currentLine, this.offset))) this.advanceOffset(1, true)
        //     } else {
        //       data.padding = match[0].length + spacesAfterMarker
        //     }
        //     return data
    }
    pub fn closeUnmatchedBlocks() {
        // closeUnmatchedBlocks() {
        //     if (!this.allClosed) {
        //       while (this.oldtip !== this.lastMatchedContainer) {
        //         const parent = this.oldtip.parent!
        //         this.finalize(this.oldtip, this.lineNumber - 1)
        //         this.oldtip = parent
        //       }
        //       this.allClosed = true
        //     }
    }
    // Original TypeScript signature (returns Continue).
    pub fn continueBlock(_container: BNode) {
        // continueBlock(container: BNode): Continue {
        //     const ln = this.currentLine
        //     switch (container.type) {
        //       case "document":
        //       case "list":
        //         return 0
        //       case "block_quote":
        //         if (!this.indented && peek(ln, this.nextNonspace) === C_GREATERTHAN) {
        //           this.advanceNextNonspace()
        //           this.advanceOffset(1, false)
        //           if (isSpaceOrTab(peek(ln, this.offset))) this.advanceOffset(1, true)
        //           return 0
        //         }
        //         return 1
        //       case "item": {
        //         const ld = container.listData!
        //         if (this.blank) {
        //           if (container.children.length === 0) return 1
        //           this.advanceNextNonspace()
        //         } else if (this.indent >= ld.markerOffset + ld.padding) {
        //           this.advanceOffset(ld.markerOffset + ld.padding, true)
        //         } else {
        //           return 1
        //         }
        //         return 0
        //       }
        //       case "heading":
        //       case "thematic_break":
        //         return 1
        //       case "code_block": {
        //         const indent = this.indent
        //         if (container.isFenced) {
        //           const match =
        //             indent <= 3 &&
        //             ln.charAt(this.nextNonspace) === container.fenceChar &&
        //             ln.slice(this.nextNonspace).match(reClosingCodeFence)
        //           if (match && match[0].length >= container.fenceLength) {
        //             container.fenceClosed = true
        //             this.finalize(container, this.lineNumber)
        //             return 2
        //           }
        //           let i = container.fenceOffset
        //           while (i > 0 && isSpaceOrTab(peek(ln, this.offset))) {
        //             this.advanceOffset(1, true)
        //             i--
        //           }
        //         } else if (indent >= CODE_INDENT) {
        //           this.advanceOffset(CODE_INDENT, true)
        //         } else if (this.blank) {
        //           this.advanceNextNonspace()
        //         } else {
        //           return 1
        //         }
        //         return 0
        //       }
        //       case "html_block":
        //         return this.blank && (container.htmlBlockType === 6 || container.htmlBlockType === 7) ? 1 : 0
        //       case "paragraph":
        //         return this.blank ? 1 : 0
        //       case "table":
        // // ... (truncated 10 lines)
    }
    pub fn finalizeBlock(_block: BNode) {
        // finalizeBlock(block: BNode) {
        //     switch (block.type) {
        //       case "list": {
        //         const items = block.children
        //         const memo = block.listMemo!
        //         const start = block.listData!.tight ? Math.max(0, memo.tightChecked - 1) : items.length
        //         outer: for (let i = start; i < items.length; i++) {
        //           const item = items[i]!
        //           if (i + 1 < items.length && endsWithBlankLine(item, items[i + 1])) {
        //             block.listData!.tight = false
        //             break
        //           }
        //           const subs = item.children
        //           for (let j = 0; j < subs.length; j++) {
        //             if (j + 1 < subs.length && endsWithBlankLine(subs[j]!, subs[j + 1])) {
        //               block.listData!.tight = false
        //               break outer
        //             }
        //           }
        //         }
        //         if (block.listData!.tight && items.length > 1 && !block.forked) {
        //           memo.tightChecked = Math.max(memo.tightChecked, items.length - 1)
        //         }
        //         block.endLine = block.lastChild!.endLine
        //         break
        //       }
        //       case "item":
        //         if (block.lastChild) block.endLine = block.lastChild.endLine
        //         else block.endLine = block.startLine
        //         break
        //       case "code_block":
        //         if (block.isFenced) {
        //           const content = block.content
        //           const newlinePos = content.indexOf("\n")
        //           const firstLine = content.slice(0, newlinePos)
        //           block.info = unescapeString(firstLine.trim())
        //           block.literal = content.slice(newlinePos + 1)
        //         } else {
        //           const lines = block.content.split("\n")
        //           while (lines.length > 0 && /^[ \t]*$/.test(lines[lines.length - 1]!)) lines.pop()
        //           block.literal = lines.join("\n") + "\n"
        //           block.endLine = block.startLine + lines.length - 1
        //         }
        //         block.content = ""
        //         break
        //       case "html_block":
        //         block.literal = block.content.replace(/\n$/, "")
        //         block.content = ""
        //         break
        //       case "paragraph": {
        //         let pos: number
        //         while (
        //           peek(block.content, 0) === C_OPEN_BRACKET &&
        //           (pos = this.parseRef(block.content, block.startLine))
        //         ) {
        //           block.content = block.content.slice(pos)
        //         }
        //         if (isBlank(block.content)) block.defsOnly = true
        //         break
        //       }
        // // ... (truncated 8 lines)
    }
    // Original TypeScript signature (returns number).
    pub fn parseRef(_s: String, _startLine: f64) {
        // parseRef(s: string, startLine: number): number {
        //     if (this.forkMode && !this.refmapCloned) {
        //       this.refmap = new Map(this.refmap)
        //       this.refmapCloned = true
        //     }
        //     const before = this.refmap.size
        //     const pos = parseReference(s, this.refmap)
        //     if (pos && this.refmap.size > before) {
        //       // the newest key is the last inserted
        //       let lastKey = ""
        //       for (const key of this.refmap.keys()) lastKey = key
        //       const def = this.refmap.get(lastKey)
        //       if (def) def.line = startLine
        //       this.refsAdded.push(lastKey)
        //     }
        //     return pos
    }
    // Original TypeScript signature (returns 0 | 1 | 2).
    pub fn tryStart(_i: f64, _container: BNode) {
        //
    }
    // Original TypeScript signature (returns content
            const lastNl = body.lastIndexOf("\n")
            const headerLine = body.slice(lastNl + 1)
            const align = parseAlign(rest)
            if (headerLine.trim() === "|") return 0
            const header = splitTableRow(headerLine)
            if (header.length !== align.length) return 0
            if (!rest.includes("|") && !rest.includes(":")) return 0
            this.closeUnmatchedBlocks()
            const parent = container.parent!
            const table = this.newNode("table", this.lineNumber - 1)
            table.align = align
            table.header = header
            table.parent = parent
            if (lastNl < 0)).
    pub fn slice(_0: String, __1: String) {
        // slice(0, -1) : content
        //         const lastNl = body.lastIndexOf("\n")
        //         const headerLine = body.slice(lastNl + 1)
        //         const align = parseAlign(rest)
        //         if (headerLine.trim() === "|") return 0
        //         const header = splitTableRow(headerLine)
        //         if (header.length !== align.length) return 0
        //         if (!rest.includes("|") && !rest.includes(":")) return 0
        //         this.closeUnmatchedBlocks()
        //         const parent = container.parent!
        //         const table = this.newNode("table", this.lineNumber - 1)
        //         table.align = align
        //         table.header = header
        //         table.parent = parent
        //         if (lastNl < 0) {
        //           parent.children[parent.children.indexOf(container)] = table
    }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// CommonMark 0.31.2 block parser: a line-by-line port of commonmark.js `blocks.js`, extended with GFM tables and
// Romacode's `$$`/`$` display-math blocks. The parser is persistent: complete lines are incorporated once, and the
// streaming tail is produced by forking only the open spine (the open last-child chain) of the tree.









const EMPTY_ALIGN: TableAlign[] = []
const EMPTY_STRINGS: string[] = []



const CODE_INDENT = 4
const C_TAB = 9
const C_GREATERTHAN = 62
const C_LESSTHAN = 60
const C_SPACE = 32
const C_OPEN_BRACKET = 91

const reHtmlBlockOpen: RegExp[] = [
  /./,
  /^<(?:script|pre|textarea|style)(?:\s|>|$)/i,
  /^<!--/,
  /^<[?]/,
  /^<![A-Za-z]/,
  /^<!\[CDATA\[/,
  /^<[/]?(?:address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h[123456]|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|nav|noframes|ol|optgroup|option|p|param|section|search|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul)(?:\s|[/]?[>]|$)/i,
  new RegExp("^(?:" + OPENTAG + "|" + CLOSETAG + ")\\s*$", "i"),
]

const reHtmlBlockClose: RegExp[] = [/./, /<\/(?:script|pre|textarea|style)>/i, /-->/, /\?>/, />/, /\]\]>/]

const reNonSpace = /[^ \t\f\v\r\n]/
const reBulletListMarker = /^[*+-]/
const reOrderedListMarker = /^(\d{1,9})([.)])/
const reATXHeadingMarker = /^#{1,6}(?:[ \t]+|$)/
const reCodeFence = /^`{3,}(?!.*`)|^~{3,}/
const reClosingCodeFence = /^(?:`{3,}|~{3,})(?=[ \t]*$)/
const reSetextHeadingLine = /^(?:=+|-+)[ \t]*$/
const reTableDelimiterRow = /^\|?[ \t]*:?-+:?[ \t]*(?:\|[ \t]*:?-+:?[ \t]*)*\|?[ \t]*$/

const isBlank = (s: string) => !reNonSpace.test(s)
const isSpaceOrTab = (c: number) => c === C_SPACE || c === C_TAB
const peek = (ln: string, pos: number) => (pos < ln.length ? ln.charCodeAt(pos) : -1)

function isThematicBreak(ln: string, start: number): boolean {
  const marker = peek(ln, start)
  if (marker !== 0x2a /* * */ && marker !== 0x5f /* _ */ && marker !== 0x2d /* - */) return false
  let count = 0
  for (let i = ln.length - 1; i >= start; i--) {
    const c = ln.charCodeAt(i)
    if (c === marker) count++
    else if (c !== C_SPACE && c !== C_TAB) return false
  }
  return count >= 3
}

function isMaybeSpecial(c: number, ext: boolean): boolean {
  switch (c) {
    case 0x23: // #
    case 0x60: // `
    case 0x7e: // ~
    case 0x2a: // *
    case 0x2b: // +
    case 0x5f: // _
    case 0x3d: // =
    case 0x3c: // <
    case 0x3e: // >
    case 0x2d: // -
      return true
    case 0x7c: // |
    case 0x3a: // :
    case 0x24: // $
      return ext
    default:
      return c >= 0x30 && c <= 0x39
  }
}

function endsWithBlankLine(block: BNode, next: BNode | undefined): boolean {
  return next !== undefined && block.endLine !== next.startLine - 1
}

/** Split a GFM table row into raw cell strings (escaped pipes stay escaped; they are unescaped per cell later) */


function isEscapedAt(s: string, idx: number): boolean {
  let backslashes = 0
  for (let k = idx - 1; k >= 0 && s.charCodeAt(k) === 0x5c; k--) backslashes++
  return backslashes % 2 === 1
}

function parseAlign(delimiterRow: string): TableAlign[] {
  return splitTableRow(delimiterRow).map((cell) => {
    const left = cell.startsWith(":")
    const right = cell.endsWith(":")
    if (left && right) return "center"
    if (right) return "right"
    if (left) return "left"
    return null
  })
}



type Continue = 0 | 1 | 2


      case 6: {
        // list item
        const first = peek(this.currentLine, this.nextNonspace)
        let data: ListData | null
        if (
          (!this.indented || container.type === "list") &&
          (first === 0x2a || first === 0x2b || first === 0x2d || (first >= 0x30 && first <= 0x39)) &&
          (data = this.parseListMarker(container))
        ) {
          this.closeUnmatchedBlocks()
          if (this.tip.type !== "list" || !listsMatch(container.listData, data)) {
            container = this.addChild("list", this.nextNonspace)
            container.listData = data
          }
          container = this.addChild("item", this.nextNonspace)
          container.listData = data
          return 1
        }
        return 0
      }
      case 7: {
        // indented code block
        if (this.indented && this.tip.type !== "paragraph" && !this.blank) {
          this.advanceOffset(CODE_INDENT, true)
          this.closeUnmatchedBlocks()
          this.addChild("code_block", this.offset)
          return 2
        }
        return 0
      }
      case 9: {
        // Romacode display math: `$$` or `$` alone on a line, closed by the same delimiter alone on a line
        if (!this.options.math || this.indent !== 0 || this.tip.type === "paragraph" || container.type === "paragraph") {
          return 0
        }
        const rest = this.currentLine.slice(this.nextNonspace)
        if ((rest === "$$" || rest === "$") && !this.disallowMath.has(this.lineNumber)) {
          this.closeUnmatchedBlocks()
          const b = this.addChild("math_block", this.nextNonspace)
          b.mathDelimiter = rest
          b.mathLines = -1
          this.advanceOffset(this.currentLine.length - this.offset, false)
          return 2
        }
        return 0
      }
    }
    return 0
  }

  advanceOffset(count: number, columns = false) {
    const currentLine = this.currentLine
    let c: string | undefined
    while (count > 0 && (c = currentLine[this.offset])) {
      if (c === "\t") {
        const charsToTab = 4 - (this.column % 4)
        if (columns) {
          this.partiallyConsumedTab = charsToTab > count
          const charsToAdvance = charsToTab > count ? count : charsToTab
          this.column += charsToAdvance
          this.offset += this.partiallyConsumedTab ? 0 : 1
          count -= charsToAdvance
        } else {
          this.partiallyConsumedTab = false
          this.column += charsToTab
          this.offset += 1
          count -= 1
        }
    "#;
