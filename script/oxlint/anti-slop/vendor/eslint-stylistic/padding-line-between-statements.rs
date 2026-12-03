//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/vendor/eslint-stylistic/padding-line-between-statements.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ESTree, Context as RuleContext, SourceCode, Token as SyntaxToken, Comment, CreateRule, Location } from '@oxlint/plugins'
//   import type {
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns CreateRule).
pub fn createPaddingLineRule(_options: RuleOptions) {
    // return {
    //   meta: {
    //     type: 'layout',
    //     docs: {
    //       description: 'Require or disallow padding lines between statements',
    //     },
    //     fixable: 'whitespace',
    //     hasSuggestions: false,
    //     // This is intentionally an array schema as you can pass 0..n config objects
    //     schema: {
    //       $defs: {
    //         paddingType: {
    //           type: 'string',
    //           enum: Object.keys(PaddingTypes),
    //         },
    //         statementType: {
    //           type: 'string',
    //           enum: Object.keys(StatementTypes),
    //         },
    //         selectorOption: {
    //           type: 'object',
    //           properties: {
    //             selector: {
    //               type: 'string',
    //             },
    //             lineMode: {
    //               type: 'string',
    //               enum: ['any', 'singleline', 'multiline'],
    //             },
    //           },
    //           required: ['selector'],
    //           additionalProperties: false,
    //         },
    //         statementMatcher: {
    //           anyOf: [
    //             { $ref: '#/$defs/statementType' },
    //             { $ref: '#/$defs/selectorOption' },
    //           ],
    //         },
    //         statementOption: {
    //           anyOf: [
    //             { $ref: '#/$defs/statementMatcher' },
    //             {
    //               type: 'array',
    //               items: { $ref: '#/$defs/statementMatcher' },
    //               minItems: 1,
    //               uniqueItems: true,
    //               additionalItems: false,
    //             },
    //           ],
    //         },
    //       },
    //       type: 'array',
    //       additionalItems: false,
    //       items: {
    //         type: 'object',
    //         properties: {
    //           blankLine: { $ref: '#/$defs/paddingType' },
    //           prev: { $ref: '#/$defs/statementOption' },
    //           next: { $ref: '#/$defs/statementOption' },
    // // ... (truncated 252 lines)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Vendored from ESLint Stylistic; see UPSTREAM.md and LICENSE in this directory.

type ASTNode = ESTree.Node
type Token = SyntaxToken | Comment


const CJS_EXPORT = /^(?:module\s*\.\s*)?exports(?:\s*\.|\s*\[|$)/u
const CJS_IMPORT = /^require\(/u

/**
 * This rule is a replica of padding-line-between-statements.
 *
 * Ideally we would want to extend the rule support typescript specific support.
 * But since not all the state is exposed by the eslint and eslint has frozen stylistic rules,
 * (see - https://eslint.org/blog/2020/05/changes-to-rules-policies for details.)
 * we are forced to re-implement the rule here.
 *
 * We have tried to keep the implementation as close as possible to the eslint implementation, to make
 * patching easier for future contributors.
 *
 * Reference rule - https://github.com/eslint/eslint/blob/main/lib/rules/padding-line-between-statements.js
 */

type NodeTest = (
  node: ASTNode,
  sourceCode: SourceCode,
) => boolean

interface NodeTestObject {
  test: NodeTest
}

const LT = `[${Array.from(LINEBREAKS).join('')}]`
const PADDING_LINE_SEQUENCE = new RegExp(
  String.raw`^(\s*?${LT})\s*${LT}(\s*;?)$`,
  'u',
)

function isSelectorOption(option: StatementOption): option is SelectorOption {
  return typeof option === 'object' && !Array.isArray(option)
}

/**
 * Creates tester which check if a node starts with specific keyword with the
 * appropriate AST_NODE_TYPES.
 * @param keyword The keyword to test.
 * @returns the created tester.
 * @private
 */
function newKeywordTester(
  type: string | string[],
  keyword: string,
): NodeTestObject {
  return {
    test(node, sourceCode): boolean {
      const isSameKeyword = sourceCode.getFirstToken(node)?.value === keyword
      const isSameType = Array.isArray(type)
        ? type.includes(node.type)
        : type === node.type

      return isSameKeyword && isSameType
    },
  }
}

/**
 * Creates tester which check if a node is specific type.
 * @param type The node type to test.
 * @returns the created tester.
 * @private
 */
function newNodeTypeTester(type: string): NodeTestObject {
  return {
    test: (node): boolean => node.type === type,
  }
}

/**
 * Checks the given node is an expression statement of IIFE.
 * @param node The node to check.
 * @returns `true` if the node is an expression statement of IIFE.
 * @private
 */
function isIIFEStatement(node: ASTNode): boolean {
  if (node.type === 'ExpressionStatement') {
    let expression = skipChainExpression(node.expression)
    if (expression.type === 'UnaryExpression')
      expression = skipChainExpression(expression.argument)

    if (expression.type === 'CallExpression') {
      let node: ASTNode = expression.callee
      while (node.type === 'SequenceExpression') {
        const lastExpression = node.expressions.at(-1)
        if (lastExpression === undefined)
          throw new Error('Padding rule invariant: sequence expression is empty')
        node = lastExpression
      }

      return isFunction(node)
    }
  }
  return false
}

/**
 * Checks the given node is a CommonJS require statement
 * @param node The node to check.
 * @returns `true` if the node is a CommonJS require statement.
 * @private
 */
function isCJSRequire(node: ASTNode): boolean {
  if (node.type === 'VariableDeclaration') {
    const declaration = node.declarations[0]
    if (declaration?.init) {
      let call = declaration?.init
      while (call.type === 'MemberExpression')
        call = call.object

      if (
        call.type === 'CallExpression'
        && call.callee.type === 'Identifier'
      ) {
        return call.callee.name === 'require'
      }
    }
  }
  return false
}

/**
 * Checks whether the given node is a block-like statement.
 * This checks the last token of the node is the closing brace of a block.
 * @param sourceCode The source code to get tokens.
 * @param node The node to check.
 * @returns `true` if the node is a block-like statement.
 * @private
 */
function isBlockLikeStatement(
  node: ASTNode,
  sourceCode: SourceCode,
): boolean {
  // do-while with a block is a block-like statement.
  if (
    node.type === 'DoWhileStatement'
    && node.body.type === 'BlockStatement'
  ) {
    return true
  }

  /**
   * IIFE is a block-like statement specially from
   * JSCS#disallowPaddingNewLinesAfterBlocks.
   */
  if (isIIFEStatement(node))
    return true

  // Checks the last token is a closing brace of blocks.
  const lastToken = sourceCode.getLastToken(node, isNotSemicolonToken)
  const belongingNode
    = lastToken && isClosingBraceToken(lastToken)
      ? sourceCode.getNodeByRangeIndex(lastToken.range[0])
      : null

  return (
    !!belongingNode
    && (belongingNode.type === 'BlockStatement'
      || belongingNode.type === 'SwitchStatement')
  )
}

/**
 * Check whether the given node is a directive or not.
 * @param node The node to check.
 * @param sourceCode The source code object to get tokens.
 * @returns `true` if the node is a directive.
 */
function isDirective(
  node: ASTNode,
  sourceCode: SourceCode,
): boolean {
  return (
    isTopLevelExpressionStatement(node)
    && node.expression.type === 'Literal'
    && typeof node.expression.value === 'string'
    && !isParenthesized(node.expression, sourceCode)
  )
}

/**
 * Check whether the given node is a part of directive prologue or not.
 * @param node The node to check.
 * @param sourceCode The source code object to get tokens.
 * @returns `true` if the node is a part of directive prologue.
 */
function isDirectivePrologue(
  node: ASTNode,
  sourceCode: SourceCode,
): boolean {
  if (
    isDirective(node, sourceCode)
    && node.parent
    && 'body' in node.parent
    && Array.isArray(node.parent.body)
  ) {
    for (const sibling of node.parent.body) {
      if (sibling === node)
        break

      if (!isDirective(sibling, sourceCode))
        return false
    }
    return true
  }
  return false
}

/**
 * Checks the given node is a CommonJS export statement
 * @param node The n"#;
