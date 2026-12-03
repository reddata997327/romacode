//! Rust counterpart of the TypeScript module `romacode/packages/patchmark/src/inline.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { decodeEntity, ENTITY_PATTERN, ESCAPABLE, normalizeURI, unescapeString } from "./entities"
//   import type { InlineNode, MathDelimiter } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ReferenceDef {
    pub href: String,
    pub title: Option<String>,
    pub raw: Option<String>,
    pub line: Option<f64>,
}
pub type RefMap = String /* Map<string, ReferenceDef> */; // original: type RefMap = Map<string, ReferenceDef>
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InlineParseOptions {
    pub gfm: Option<bool>,
    pub math: Option<bool>,
    pub defs: Option<String /* ReadonlyMap<string, ReferenceDef> */>,
    pub unresolvedRefs: Option<String /* Set<string> */>,
    pub usedRefs: Option<String /* Set<string> */>,
}
pub const OPENTAG_SOURCE: &str = r#""<" + TAGNAME + ATTRIBUTE + "*\\s*/?>""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const CLOSETAG_SOURCE: &str = r#""</" + TAGNAME + "\\s*[>]""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns string).
pub fn normalizeReference(_label: String) {
    // return label
    //     .slice(1, label.length - 1)
    //     .trim()
    //     .replace(/[ \t\r\n]+/g, " ")
    //     .toLowerCase()
    //     .toUpperCase()
}
// Original TypeScript signature (returns number).
pub fn parseReference(_s: String, _refmap: RefMap) {
    // return sharedParser.parseReference(s, refmap)
}
// Original TypeScript signature (returns InlineNode[]).
pub fn parseInlines(_raw: String, _options: String /* InlineParseOptions = {} */) {
    // const gfm = options.gfm !== false
    //   const math = options.math !== false
    //   const src = raw.trim()
    //   if (!src) return []
    //   if (!isSpecialFastPath(src, gfm, math)) return [{ type: "text", text: src }]
    //
    //   const p = sharedParser
    //   p.refmap = options.defs ?? EMPTY_REFMAP
    //   p.gfm = gfm
    //   p.math = math
    //   p.reMain = gfm ? (math ? reMainGfmMath : reMainGfm) : math ? reMainMath : reMainCore
    //   p.unresolvedRefs = options.unresolvedRefs
    //   p.usedRefs = options.usedRefs
    //   const root = p.parse(src)
    //   return convertChildren(root, gfm, false)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// CommonMark 0.31.2 inline parser (a port of commonmark.js's delimiter-stack and bracket-stack algorithm),
// extended with GFM strikethrough and extended autolinks, and Romacode's `$…$`, `$$…$$`, and `\(…\)` math.








const C_NEWLINE = 10
const C_ASTERISK = 42
const C_UNDERSCORE = 95
const C_BACKTICK = 96
const C_OPEN_BRACKET = 91
const C_CLOSE_BRACKET = 93
const C_LESSTHAN = 60
const C_BANG = 33
const C_BACKSLASH = 92
const C_AMPERSAND = 38
const C_OPEN_PAREN = 40
const C_CLOSE_PAREN = 41
const C_COLON = 58
const C_TILDE = 126
const C_DOLLAR = 36

const ESCAPED_CHAR = "\\\\" + ESCAPABLE
const TAGNAME = "[A-Za-z][A-Za-z0-9-]*"
const ATTRIBUTENAME = "[a-zA-Z_:][a-zA-Z0-9:._-]*"
const UNQUOTEDVALUE = "[^\"'=<>`\\x00-\\x20]+"
const SINGLEQUOTEDVALUE = "'[^']*'"
const DOUBLEQUOTEDVALUE = '"[^"]*"'
const ATTRIBUTEVALUE = "(?:" + UNQUOTEDVALUE + "|" + SINGLEQUOTEDVALUE + "|" + DOUBLEQUOTEDVALUE + ")"
const ATTRIBUTEVALUESPEC = "(?:\\s*=\\s*" + ATTRIBUTEVALUE + ")"
const ATTRIBUTE = "(?:\\s+" + ATTRIBUTENAME + ATTRIBUTEVALUESPEC + "?)"
const HTMLCOMMENT = "<!-->|<!--->|<!--[\\s\\S]*?-->"
const PROCESSINGINSTRUCTION = "[<][?][\\s\\S]*?[?][>]"
const DECLARATION = "<![A-Za-z]+[^>]*>"
const CDATA = "<!\\[CDATA\\[[\\s\\S]*?\\]\\]>"
const HTMLTAG = "(?:" + OPENTAG + "|" + CLOSETAG + "|" + HTMLCOMMENT + "|" + PROCESSINGINSTRUCTION + "|" + DECLARATION + "|" + CDATA + ")"
const reHtmlTag = new RegExp(HTMLTAG, "y")

const rePunctuation = /^[!"#$%&'()*+,\-./:;<=>?@[\]\\^_`{|}~\p{P}\p{S}]/u
const reLinkTitle = new RegExp(
  '(?:"(' +
    ESCAPED_CHAR +
    '|\\\\[^\\\\]|[^\\\\"\\x00])*"' +
    "|'(" +
    ESCAPED_CHAR +
    "|\\\\[^\\\\]|[^\\\\'\\x00])*'" +
    "|\\((" +
    ESCAPED_CHAR +
    "|\\\\[^\\\\]|[^\\\\()\\x00])*\\))",
  "y",
)
const reLinkDestinationBraces = /(?:<(?:[^<>\n\\\x00]|\\.)*>)/y
const reEscapable = new RegExp("^" + ESCAPABLE)
const reEntityHere = new RegExp(ENTITY_PATTERN, "iy")
const reTicks = /`+/g
const reTicksHere = /`+/y
const reEmailAutolink =
  /<([a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*)>/y
const reAutolink = /<[A-Za-z][A-Za-z0-9.+-]{1,31}:[^<>\x00-\x20]*>/iy
const reSpnl = / *(?:\n *)?/y
const reWhitespaceChar = /^[ \t\n\x0b\x0c\x0d]/
const reUnicodeWhitespaceChar = /^\s/
const reFinalSpace = / *$/
const reInitialSpace = / */y
const reSpaceAtEndOfLine = / *(?:\n|$)/y
const reLinkLabel = /\[(?:[^\\[\]]|\\.){0,1000}\]/sy
const reMainCore = /[^\n`[\]\\!<&*_'"]+/y
const reMainGfm = /[^\n`[\]\\!<&*_'"~]+/y
const reMainMath = /[^\n`[\]\\!<&*_'"$]+/y
const reMainGfmMath = /[^\n`[\]\\!<&*_'"~$]+/y

// Romacode's marked math extension (packages/ui/src/context/marked-parser.tsx), verbatim
const reInlineDollarMath =
  /\$\$(?!\$)((?:\\.|[^\\\n])*?(?:\\.|[^\\\n$]))\$\$|\$(?=[^\s$])((?:\\.|[^\\\n$])*?(?:\\\S|[^\s\\$]))\$(?!\w)/y
const reInlineParenMath = /\\\(((?:\\.|[^\\\n])*?)\\\)/y

type NodeType =
  | "text"
  | "softbreak"
  | "linebreak"
  | "code"
  | "emph"
  | "strong"
  | "del"
  | "link"
  | "image"
  | "html_inline"
  | "math"
  | "root"

class INode {
  type: NodeType
  literal = ""
  escaped = false
  destination = ""
  title = ""
  delimiter: MathDelimiter = "dollar"
  display = false
  parent: INode | null = null
  first: INode | null = null
  last: INode | null = null
  next: INode | null = null
  prev: INode | null = null

  constructor(type: NodeType, literal = "") {
    this.type = type
    this.literal = literal
  }

  appendChild(child: INode) {
    child.unlink()
    child.parent = this
    if (this.last) {
      this.last.next = child
      child.prev = this.last
      this.last = child
    } else {
      this.first = child
      this.last = child
    }
  }

  insertAfter(sibling: INode) {
    sibling.unlink()
    sibling.next = this.next
    if (sibling.next) sibling.next.prev = sibling
    sibling.prev = this
    this.next = sibling
    sibling.parent = this.parent
    if (sibling.parent && !sibling.next) sibling.parent.last = sibling
  }

  insertBefore(sibling: INode) {
    sibling.unlink()
    sibling.prev = this.prev
    if (sibling.prev) sibling.prev.next = sibling
    sibling.next = this
    this.prev = sibling
    sibling.parent = this.parent
    if (sibling.parent && !sibling.prev) sibling.parent.first = sibling
  }

  unlink() {
    if (this.prev) this.prev.next = this.next
    else if (this.parent) this.parent.first = this.next
    if (this.next) this.next.prev = this.prev
    else if (this.parent) this.parent.last = this.prev
    this.parent = null
    this.next = null
    this.prev = null
  }
}

interface Delimiter {
  cc: number
  numdelims: number
  origdelims: number
  node: INode
  previous: Delimiter | null
  next: Delimiter | null
  canOpen: boolean
  canClose: boolean
}

interface Bracket {
  node: INode
  previous: Bracket | null
  previousDelimiter: Delimiter | null
  index: number
  image: boolean
  active: boolean
  bracketAfter: boolean
}

const text = (s: string) => new INode("text", s)

/** Normalize a link label: strip brackets, trim, collapse whitespace, Unicode case fold */


function isSpecialFastPath(src: string, gfm: boolean, math: boolean): boolean {
  for (let i = 0; i < src.length; i++) {
    const c = src.charCodeAt(i)
    if (
      c === C_NEWLINE ||
      c === C_BACKSLASH ||
      c === C_BACKTICK ||
      c === C_ASTERISK ||
      c === C_UNDERSCORE ||
      c === C_OPEN_BRACKET ||
      c === C_CLOSE_BRACKET ||
      c === C_BANG ||
      c === C_LESSTHAN ||
      c === C_AMPERSAND ||
      (gfm && (c === C_TILDE || c === C_COLON || c === 0x40 /* @ */ || c === 0x2e /* . */)) ||
      (math && c === C_DOLLAR)
    ) {
      return true
    }
  }
  return false
}

class InlineParser {
  subject = ""
  pos = 0
  delimiters: Delimiter | null = null
  brackets: Bracket | null = null
  refmap: ReadonlyMap<string, ReferenceDef> = new Map()
  gfm = false
  math = false
  reMain = reMainCore
  tickRuns: Map<number, number[]> | null = nu"#;
