//! Rust counterpart of the TypeScript module `romacode/packages/codemode/src/codemode/scan.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { AnyNode, BlockStatement, ModuleDeclaration, Pattern, Program, Statement } from "acorn"
//   import { Result } from "effect"
//   import type { Diagnostic } from "./codemode.js"
//   import { diagnostic } from "./diagnostic.js"
//   import { formatLocation, moduleName, parseProgram } from "psychoscript/effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Result.Result<ReadonlyArray<string>, Diagnostic>).
pub fn scanTools(_code: String) {
    // if (code.trim().length === 0) return Result.fail({ kind: "ParseError", message: "Code cannot be empty." })
    //   const parsed = parseProgram(code)
    //   if (!parsed.ok) return Result.fail(diagnostic(parsed.error))
    //   return scanProgram(parsed.program, []).pipe(Result.map((scanned) => scanned.tools))
}
// Original TypeScript signature (returns Result.Result<ProgramScan, Diagnostic>).
pub fn scanProgram(_program: Program, _globals: String /* ReadonlyArray<string> */, _forwardingMembers: Vec<String /* ReadonlyArray<string> = */>) {
    // const tools = new Set<string>()
    //   const referenced = new Map<string, GlobalUse[]>()
    //   const localUses = new Map<Set<string>, Map<string, Set<string | undefined>>>()
    //   const modules = new Set<string>()
    //   const scopes: Array<Set<string>> = [collectScope(program, true)]
    //   const ancestors: Array<AnyNode> = []
    //
    //   // A binding may be referenced in a closure before its initializer appears in the walk.
    //   const bindingUses = (scope: Set<string>, name: string) => {
    //     const locals = localUses.get(scope) ?? new Map<string, Set<string | undefined>>()
    //     localUses.set(scope, locals)
    //     const uses = locals.get(name) ?? new Set<string | undefined>()
    //     locals.set(name, uses)
    //     return uses
    //   }
    //
    //   const fail = (node: AnyNode, message: string): Diagnostic => {
    //     const loc = node.loc?.start ? { line: node.loc.start.line, column: node.loc.start.column + 1 } : undefined
    //     return {
    //       kind: "UnsupportedSyntax",
    //       message: `${message}${loc ? formatLocation(loc) : ""}`,
    //       ...(loc ? { location: loc } : {}),
    //     }
    //   }
    //
    //   const visit = (node: AnyNode | null | undefined): Diagnostic | undefined => {
    //     if (!node) return undefined
    //
    //     if (
    //       node.type === "Identifier" &&
    //       (globals.length > 0 || node.name === "tools") &&
    //       isReferencePosition(node, ancestors.at(-1))
    //     ) {
    //       const scope = scopes.findLast((scope) => scope.has(node.name))
    //       if (scope && globals.length > 0)
    //         bindingUses(scope, node.name).add(resultMember(node, ancestors, ancestors.length - 1, forwardingMembers))
    //
    //       if (!scope && node.name === "tools") {
    //         const chain = readStaticToolCall(node, ancestors)
    //         if (!chain.ok) return fail(chain.node, chain.reason)
    //         tools.add(chain.path)
    //         return undefined
    //       }
    //
    //       if (!scope && globals.includes(node.name)) {
    //         const uses = referenced.get(node.name) ?? []
    //         referenced.set(node.name, uses)
    //         const property = ancestors.at(-1)
    //         const member =
    //           property?.type === "MemberExpression" && property.object === node ? memberName(property) : undefined
    //         const call = ancestors.at(-2)
    //         if (member === undefined || call?.type !== "CallExpression" || call.callee !== property) {
    //           uses.push({ member, resultMembers: [undefined] })
    //           return undefined
    //         }
    //         const result = valueUse(call, ancestors, ancestors.length - 3)
    //         if (result.parent?.type === "ExpressionStatement") {
    //           uses.push({ member, resultMembers: [] })
    //           return undefined
    //         }
    // // ... (truncated 39 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/**
 * Extracts every `tools.<path>` referenced by a Code Mode program, in first-seen order. Fails on syntax errors,
 * dynamic bracket access (`tools[name]`), or aliasing/passing `tools` rather than calling `tools.<path>(...)` directly.
 */


interface ProgramScan {
  readonly tools: ReadonlyArray<string>
  readonly globals: ReadonlyMap<string, ReadonlyArray<GlobalUse>>
  readonly modules: ReadonlySet<string>
}

interface GlobalUse {
  readonly member?: string
  // First non-forwarding member used on a call's result. Undefined means the value escaped or was used dynamically.
  readonly resultMembers: Iterable<string | undefined>
}

/** Scans a parsed program's static tool calls, references to the given globals, and literal module loads. */


function memberName(node: Extract<AnyNode, { type: "MemberExpression" }>) {
  if (!node.computed && node.property.type === "Identifier") return node.property.name
  if (node.computed && node.property.type === "Literal" && typeof node.property.value === "string")
    return node.property.value
}

/** Skip wrappers that leave the wrapped value available for another access. */
function valueUse(value: AnyNode, ancestors: ReadonlyArray<AnyNode>, index: number) {
  for (; index >= 0; index--) {
    const parent = ancestors[index]
    if (
      (parent.type === "AwaitExpression" && parent.argument === value) ||
      (parent.type === "ChainExpression" && parent.expression === value)
    ) {
      value = parent
      continue
    }
    return { value, parent, index }
  }
  return { value, parent: undefined, index }
}

function resultMember(
  value: AnyNode,
  ancestors: ReadonlyArray<AnyNode>,
  index: number,
  forwardingMembers: ReadonlyArray<string>,
): string | undefined {
  const use = valueUse(value, ancestors, index)
  if (use.parent?.type !== "MemberExpression" || use.parent.object !== use.value) return
  const name = memberName(use.parent)
  if (name === undefined || !forwardingMembers.includes(name)) return name
  const call = ancestors[use.index - 1]
  if (call?.type === "CallExpression" && call.callee === use.parent)
    return resultMember(call, ancestors, use.index - 2, forwardingMembers)
}

/** The module an `import` or `require(...)` loads, `null` when it is computed, or `undefined` for other nodes. */
function loadedModule(node: AnyNode): string | null | undefined {
  const specifier =
    node.type === "ImportDeclaration" || node.type === "ImportExpression"
      ? node.source
      : node.type === "CallExpression" && node.callee.type === "Identifier" && node.callee.name === "require"
        ? node.arguments[0]
        : undefined
  if (specifier === undefined) return undefined
  return specifier.type === "Literal" && typeof specifier.value === "string" ? specifier.value : null
}

function isReferencePosition(node: AnyNode, parent: AnyNode | undefined): boolean {
  if (!parent) return true
  if (
    parent.type === "ImportSpecifier" ||
    parent.type === "ImportDefaultSpecifier" ||
    parent.type === "ImportNamespaceSpecifier"
  )
    return false
  if (parent.type === "MemberExpression" && parent.property === node && !parent.computed) return false
  if (parent.type === "Property" && parent.key === node && !parent.computed && !parent.shorthand) return false
  if (parent.type === "MethodDefinition" && parent.key === node && !parent.computed) return false
  if (
    (parent.type === "LabeledStatement" || parent.type === "BreakStatement" || parent.type === "ContinueStatement") &&
    parent.label === node
  ) {
    return false
  }
  if (
    (parent.type === "FunctionDeclaration" || parent.type === "FunctionExpression" || parent.type === "ClassDeclaration" || parent.type === "ClassExpression") &&
    parent.id === node
  ) {
    return false
  }
  if (parent.type === "VariableDeclarator" && parent.id === node) return false
  return true
}

function readStaticToolCall(
  root: AnyNode,
  ancestors: ReadonlyArray<AnyNode>,
):
  | { readonly ok: true; readonly path: string }
  | { readonly ok: false; readonly node: AnyNode; readonly reason: string } {
  const segments: Array<string> = []
  let current = root
  let index = ancestors.length - 1

  while (index >= 0) {
    const parent = ancestors[index]!
    if (parent.type === "ChainExpression" && parent.expression === current) {
      current = parent
      index -= 1
      continue
    }
    if (parent.type !== "MemberExpression" || parent.object !== current) break
    const member = memberName(parent)
    if (member === undefined) {
      return {
        ok: false,
        node: parent.property,
        reason:
          "Automation code must reference tools statically (e.g. tools.slack.read_thread), not with dynamic bracket expressions.",
      }
    }
    segments.push(member)
    current = parent
    index -= 1
  }

  const callParent = index >= 0 ? ancestors[index] : undefined
  if (segments.length === 0 || callParent?.type !== "CallExpression" || callParent.callee !== current) {
    return {
      ok: false,
      node: current,
      reason: "Automation code must call tools directly as tools.<name>(...), not alias or pass the tools object.",
    }
  }
  return { ok: true, path: segments.join(".") }
}

function enterNodeScope(node: AnyNode): Set<string> | undefined {
  if (
    node.type === "FunctionDeclaration" ||
    node.type === "FunctionExpression" ||
    node.type === "ArrowFunctionExpression"
  ) {
    const names = new Set<string>()
    if (node.id) names.add(node.id.name)
    for (const param of node.params) collectPattern(param, names)
    if (node.body.type === "BlockStatement") {
      for (const name of collectScope(node.body, true)) names.add(name)
    }
    return names
  }
  if (node.type === "BlockStatement") return collectScope(node, false)
  if (node.type === "CatchClause") {
    const names = new Set<string>()
    if (node.param) collectPattern(node.param, names)
    return names
  }
  if (node.type === "ForStatement" && node.init?.type === "VariableDeclarat"#;
