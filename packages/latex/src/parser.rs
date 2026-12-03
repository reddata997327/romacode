//! Rust counterpart of the TypeScript module `romacode/packages/latex/src/parser.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import {
//   import {
//   import { delimiterTable, largeOperators, namedOperators, spacingCommands, symbolTable } from "./symbols"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns MathNode).
pub fn parseLatex(_source: String, _options: String /* ParseOptions = {} */) {
    // const expanded = expandLatexMacros(source, options)
    //   const maxDepth = resolvePositiveInteger(options.maxDepth, DEFAULT_MAX_NESTING_DEPTH, "maxDepth")
    //   return new Parser(expanded, options.strict ?? false, maxDepth).parse()
}
// Original TypeScript signature (returns string).
pub fn expandLatexMacros(_source: String, _options: String /* ParseOptions = {} */) {
    // const maxSourceLength = resolvePositiveInteger(options.maxSourceLength, DEFAULT_MAX_SOURCE_LENGTH, "maxSourceLength")
    //   const maxExpandedLength = resolvePositiveInteger(options.maxExpandedLength, maxSourceLength, "maxExpandedLength")
    //   const maxExpand = resolvePositiveInteger(options.maxExpand, 100, "maxExpand")
    //   const maxDepth = resolvePositiveInteger(options.maxDepth, DEFAULT_MAX_NESTING_DEPTH, "maxDepth")
    //   assertSourceLength(source, maxSourceLength)
    //   assertNestingDepth(source, maxDepth)
    //   const expanded = expandMacros(source, options.macros, maxExpand, maxExpandedLength)
    //   if (expanded !== source) assertNestingDepth(expanded, maxDepth)
    //   return expanded
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const matrixEnvironments: MatrixEnvironment[] = [
  "matrix",
  "pmatrix",
  "bmatrix",
  "Bmatrix",
  "vmatrix",
  "Vmatrix",
  "cases",
  "aligned",
  "align",
  "gathered",
  "gather",
  "smallmatrix",
  "array",
]

const accents: Readonly<Record<string, AccentKind>> = {
  hat: "hat",
  widehat: "widehat",
  bar: "bar",
  overline: "overline",
  underline: "underline",
  vec: "vec",
  tilde: "tilde",
  widetilde: "tilde",
  dot: "dot",
  ddot: "ddot",
}

const variants: Readonly<Record<string, MathVariant>> = {
  mathrm: "normal",
  textrm: "normal",
  mathnormal: "normal",
  mathbf: "bold",
  boldsymbol: "bold",
  bm: "bold",
  mathit: "italic",
  mathsf: "sans",
  mathtt: "monospace",
  mathbb: "double-struck",
  mathcal: "script",
  mathscr: "script",
  mathfrak: "fraktur",
}





function expandMacros(
  source: string,
  macros: ParseOptions["macros"],
  maxExpand: number,
  maxExpandedLength: number,
): string {
  assertSourceLength(source, maxExpandedLength, "Expanded LaTeX source")
  if (!macros || Object.keys(macros).length === 0) return source

  let result = source
  for (let pass = 0; pass < maxExpand; pass++) {
    let changed = false
    let cursor = 0
    let outputLength = 0
    const output: string[] = []
    const commands = /\\[A-Za-z@]+|\\./g

    for (const match of result.matchAll(commands)) {
      const command = match[0]
      const index = match.index
      const replacement = macros[command] ?? macros[command.slice(1)]
      if (replacement === undefined) continue
      if (typeof replacement !== "string") {
        throw new TypeError(`Macro ${command} must expand to a string`)
      }

      appendWithinLimit(output, result.slice(cursor, index), outputLength, maxExpandedLength)
      outputLength += index - cursor
      appendWithinLimit(output, replacement, outputLength, maxExpandedLength)
      outputLength += replacement.length
      cursor = index + command.length
      changed = true
    }

    if (!changed) return result
    appendWithinLimit(output, result.slice(cursor), outputLength, maxExpandedLength)
    result = output.join("")
  }

  throw new LatexParseError(`Macro expansion exceeded ${maxExpand} passes`, 0)
}

function appendWithinLimit(output: string[], value: string, currentLength: number, maximum: number): void {
  if (currentLength + value.length > maximum) {
    throw new LatexParseError(`Expanded LaTeX source exceeds the ${maximum}-character limit`, maximum)
  }
  output.push(value)
}

class Parser {
  private position = 0
  private depth = 0

  constructor(
    private readonly source: string,
    private readonly strict: boolean,
    private readonly maxDepth: number,
  ) {}

  public parse(): MathNode {
    const body = this.parseRow()
    this.skipMathWhitespace()
    if (!this.done()) this.fail(`Unexpected "${this.peek()}"`)
    return row(body)
  }

  private parseRow(stop?: () => boolean): MathNode[] {
    const body: MathNode[] = []

    while (!this.done()) {
      this.skipMathWhitespace()
      if (this.done() || stop?.()) break

      const current = this.peek()
      if (current === "}") break

      if (current === "^" || current === "_") {
        this.position++
        const script = this.parseArgument()
        const previous = body.pop() ?? { type: "row", body: [] }
        const existing = previous.type === "scripts" ? previous : { type: "scripts" as const, base: previous }
        if (current === "^") existing.superscript = script
        else existing.subscript = script
        body.push(existing)
        continue
      }

      if (current === "\\" && this.applyLimitsModifier(body)) continue
      body.push(this.parseAtom())
    }

    return body
  }

  private parseAtom(): MathNode {
    this.depth++
    if (this.depth > this.maxDepth) {
      this.depth--
      this.fail(`LaTeX nesting exceeds the ${this.maxDepth}-level limit`)
    }
    try {
      return this.parseAtomInner()
    } finally {
      this.depth--
    }
  }

  private parseAtomInner(): MathNode {
    const current = this.peek()
    if (current === "{") return this.parseGroup()
    if (current === "\\") return this.parseCommand()
    if (current === "~") {
      this.position++
      return { type: "space", width: 1 }
    }

    this.position++
    return { type: "symbol", value: current, role: inferRole(current) }
  }

  private parseCommand(): MathNode {
    const start = this.position
    const command = this.readCommand()

    if (command === "\\") return { type: "row", body: [] }
    if (command === "begin") return this.parseEnvironment()
    if (command === "frac" || command === "dfrac" || command === "tfrac" || command === "cfrac") {
      this.skipMathWhitespace()
      const alignment =
        command === "cfrac" && this.peek() === "[" ? /^\[([lr]?)\]/.exec(this.source.slice(this.position)) : undefined
      if (alignment === null) this.fail("Unsupported \\cfrac alignment; expected [l], [r], or []")
      if (alignment) this.position += alignment[0].length
      return {
        type: "fraction",
        numerator: this.parseArgument(),
        denominator: this.parseArgument(),
        bar: true,
        ...(alignment?.[1] ? { numeratorAlign: alignment[1] === "l" ? "left" : "right" } : {}),
      }
    }
    if (command === "binom" || command === "dbinom" || command === "tbinom") {
      const fraction: MathNode = {
        type: "fraction",
        numerator: this.parseArgument(),
        denominator: this.parseArgument(),
        bar: false,
      }
      return { type: "delimited", left: "(", body: fraction, right: ")" }
    }
    if (command === "sqrt") {
      const index = this.parseOptionalArgument()
      const result: MathNode = { type: "root", body: this.parseArgument() }
      if (index) result.index = index
      return result
    }
    if (command === "left") return this.parseLeftRight()
    if (command === "middle") return { type: "symbol", value: this.readDelimiter() }
    if (command === "right") {
      this.position = "#;
