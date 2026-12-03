//! Rust counterpart of the TypeScript module `romacode/packages/latex/src/layout.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { MathCell, MathLayout, MathNode, MathStyle, MathVariant, RenderLatexOptions, SymbolRole } from "./types"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns MathLayout).
pub fn layoutMath(_node: MathNode, _options: String /* RenderLatexOptions = {} */) {
    // const context: LayoutContext = {
    //     displayMode: options.displayMode ?? true,
    //     compactScripts: options.compactScripts ?? true,
    //     ...(options.color ? { style: { color: options.color } } : {}),
    //   }
    //   return asPublicLayout(layoutNode(node, context))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"interface Box {
  width: number
  height: number
  baseline: number
  cells: Array<Array<MathCell | undefined>>
}

interface LayoutContext {
  displayMode: boolean
  compactScripts: boolean
  style?: MathStyle
  variant?: MathVariant
}

const graphemeSegmenter = new Intl.Segmenter(undefined, { granularity: "grapheme" })

const superscripts: Readonly<Record<string, string>> = {
  "0": "⁰",
  "1": "¹",
  "2": "²",
  "3": "³",
  "4": "⁴",
  "5": "⁵",
  "6": "⁶",
  "7": "⁷",
  "8": "⁸",
  "9": "⁹",
  "+": "⁺",
  "-": "⁻",
  "=": "⁼",
  "(": "⁽",
  ")": "⁾",
  n: "ⁿ",
  i: "ⁱ",
}

const subscripts: Readonly<Record<string, string>> = {
  "0": "₀",
  "1": "₁",
  "2": "₂",
  "3": "₃",
  "4": "₄",
  "5": "₅",
  "6": "₆",
  "7": "₇",
  "8": "₈",
  "9": "₉",
  "+": "₊",
  "-": "₋",
  "=": "₌",
  "(": "₍",
  ")": "₎",
  a: "ₐ",
  e: "ₑ",
  h: "ₕ",
  i: "ᵢ",
  j: "ⱼ",
  k: "ₖ",
  l: "ₗ",
  m: "ₘ",
  n: "ₙ",
  o: "ₒ",
  p: "ₚ",
  r: "ᵣ",
  s: "ₛ",
  t: "ₜ",
  u: "ᵤ",
  v: "ᵥ",
  x: "ₓ",
}



function layoutNode(node: MathNode, context: LayoutContext): Box {
  switch (node.type) {
    case "row":
      return layoutRow(node.body, context)
    case "symbol":
    case "text":
    case "operator":
      return textBox(applyVariant(node.value, context.variant), context.style)
    case "space":
      return blank(node.width, 1, 0)
    case "fraction":
      return layoutFraction(node, context)
    case "root":
      return layoutRoot(node.body, node.index, context)
    case "scripts":
      return layoutScripts(node, context)
    case "delimited":
      return layoutDelimited(node.left, node.body, node.right, context)
    case "matrix":
      return layoutMatrix(node, context)
    case "brace":
      return layoutBrace(node, context)
    case "accent":
      return layoutAccent(node.accent, node.body, context)
    case "variant":
      return layoutNode(node.body, withVariant(context, node.variant))
    case "overunder":
      return layoutOverUnder(node.base, node.over, node.under, context)
    case "color":
      return layoutNode(node.body, { ...context, style: { ...context.style, color: node.color } })
  }
  throw new Error("Unsupported math node")
}

function layoutRow(nodes: MathNode[], context: LayoutContext): Box {
  if (nodes.length === 0) return blank(0, 1, 0)

  const boxes: Box[] = []
  let previousRole: SymbolRole | undefined

  for (let index = 0; index < nodes.length; index++) {
    const node = nodes[index]
    const rawRole = nodeRole(node)
    const role = normalizeBinaryRole(rawRole, previousRole, nextSignificantRole(nodes, index + 1))
    if (needsMathSpace(previousRole, role, boxes.length)) boxes.push(blank(1, 1, 0))
    boxes.push(layoutNode(node, context))
    if (node.type !== "space") previousRole = role ?? "ordinary"
  }

  return hpack(boxes)
}

function layoutFraction(node: Extract<MathNode, { type: "fraction" }>, context: LayoutContext): Box {
  const numerator = layoutNode(node.numerator, context)
  const denominator = layoutNode(node.denominator, context)
  const width = Math.max(numerator.width, denominator.width) + 2
  // Barless fractions (binomials) still reserve an axis row so surrounding
  // atoms and their stretching parentheses align between the two entries.
  const gap = 1
  const height = numerator.height + denominator.height + gap
  // TeX places a fraction's math axis on its rule (or the equivalent empty
  // axis row for a binomial). Align neighbors there, not on the denominator.
  const baseline = numerator.height
  const result = blank(width, height, baseline)

  const numeratorX =
    node.numeratorAlign === "left"
      ? 1
      : node.numeratorAlign === "right"
        ? width - numerator.width - 1
        : Math.floor((width - numerator.width) / 2)
  overlay(result, numerator, numeratorX, 0)
  if (node.bar) drawHorizontal(result, numerator.height, 0, width, "─", context.style)
  overlay(result, denominator, Math.floor((width - denominator.width) / 2), numerator.height + gap)
  return result
}

function layoutRoot(bodyNode: MathNode, indexNode: MathNode | undefined, context: LayoutContext): Box {
  const body = layoutNode(bodyNode, context)
  const index = indexNode ? layoutNode(indexNode, context) : undefined
  const indexWidth = index ? Math.max(0, index.width - 1) : 0
  // The index ends beside the overbar, never inside the hook or radicand.
  const top = Math.max(0, (index?.height ?? 1) - 1)
  const bodyX = indexWidth + 2
  const width = bodyX + body.width
  const height = top + body.height + 1
  const baseline = top + body.baseline + 1
  const result = blank(width, height, baseline)

  setCell(result, bodyX - 1, top, "╭", context.style)
  drawHorizontal(result, top, bodyX, body.width, "─", context.style)
  for (let y = top + 1; y < height - 1; y++) setCell(result, bodyX - 1, y, "│", context.style)
  setCell(result, bodyX - 2, height - 1, "╰", context.style)
  setCell(result, bodyX - 1, height - 1, "╯", context.style)
  overlay(result, body, bodyX, top + 1)
  if (index) overlay(result, index, 0, 0)
  return result
}

function layoutScripts(node: Extract<MathNode, { type: "scripts" }>, context: LayoutContext): Box {
  const superscriptNode = node.superscript && simpleNodeText(node.superscript) !== "" ? node.superscript : undefined
  const subscriptNode = node.subscript && simpleNodeText(node.subscript) !== "" ? node.subscript : undefined
  if (node.base.type === "brace" || (node.base.type === "operator" && node.base.limits && context.displayMode)) {
    return layoutOverUnder(node.base, superscriptNode, subscriptNode, context)
  }

  const base = layoutNode(node.base, context)
  if (context.compactScripts && base.height === 1) {
    const superscript = mapScript(superscriptNode ? simpleNodeText(superscriptNode) : "", superscripts)
    const subscript = mapScript(subscriptNode ? simpleNodeText(subscriptNode) : "", subscripts)
    if (superscript !== undefined && subscript !== undefined) {
      return hpack([base, textBox(superscript + subscript, context."#;
