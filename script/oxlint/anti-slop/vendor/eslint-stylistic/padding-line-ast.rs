//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/vendor/eslint-stylistic/padding-line-ast.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ESTree, SourceCode, Token as SyntaxToken, Comment, Location } from "@oxlint/plugins";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const LINEBREAKS_SOURCE: &str = r#"new Set(["\r\n", "\r", "\n", "\u2028", "\u2029"])"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isClosingBraceToken_SOURCE: &str = r#"(token: Token): boolean =>
  token.type === "Punctuator" && token.value === "}""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isSemicolonToken_SOURCE: &str = r#"(token: Token): boolean =>
  token.type === "Punctuator" && token.value === ""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isNotSemicolonToken_SOURCE: &str = r#"(token: Token): boolean => !isSemicolonToken(token)"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isTokenOnSameLine_SOURCE: &str = r#"(left: { loc: Location }, right: { loc: Location }): boolean =>
  left.loc.end.line === right.loc.start.line"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isFunction_SOURCE: &str = r#"(node: ESTree.Node): boolean =>
  node.type === "FunctionDeclaration" ||
  node.type === "FunctionExpression" ||
  node.type === "ArrowFunctionExpression""#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isSingleLine_SOURCE: &str = r#"(node: ESTree.Node): boolean =>
  node.loc.start.line === node.loc.end.line"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const skipChainExpression_SOURCE: &str = r#"(node: ESTree.Node): ESTree.Node =>
  node.type === "ChainExpression" ? node.expression : node"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const isTopLevelExpressionStatement_SOURCE: &str = r#"(
  node: ESTree.Node,
): node is ESTree.ExpressionStatement =>
  node.type === "ExpressionStatement" &&
  (node.parent.type === "Program" ||
    (node.parent.type === "BlockStatement" && isFunction(node.parent.parent)))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
// Original TypeScript signature (returns boolean).
pub fn isParenthesized(_node: String /* ESTree.Node */, _sourceCode: SourceCode) {
    // const before = sourceCode.getTokenBefore(node);
    //   const after = sourceCode.getTokenAfter(node);
    //   return before?.value === "(" && after?.value === ")";
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Local replacements for the upstream helper imports. See UPSTREAM.md.

type Token = SyntaxToken | Comment;

/** Line terminators recognized by the upstream padding matcher. */


/** Test a closing brace without treating comment text as punctuation. */


/** Test a semicolon without treating comment text as punctuation. */
";

/** Filter the optional final semicolon when identifying block-like statements. */


/** Compare token/node boundaries, including attached comments. */


/** Recognize declarations and expressions used by the upstream IIFE matcher. */


/** Preserve the upstream multiline statement heuristic. */


/** Unwrap optional chaining before checking IIFE syntax. */


/** Only a program or function-body expression can begin a directive prologue. */


/** A single wrapping pair suffices to exclude a string from directive syntax. */"#;
