//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/shared/array-method.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ESTree, Scope, SourceCode, Variable } from "@oxlint/plugins";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns ESTree.Node).
pub fn unwrapArrayExpression(_node: String /* ESTree.Node */) {
    // while (
    //     node.type === "ParenthesizedExpression" ||
    //     node.type === "ChainExpression" ||
    //     node.type === "TSAsExpression" ||
    //     node.type === "TSTypeAssertion" ||
    //     node.type === "TSNonNullExpression" ||
    //     node.type === "TSSatisfiesExpression"
    //   ) {
    //     node = node.expression;
    //   }
    //   return node;
}
// Original TypeScript signature (returns Variable | null).
pub fn resolveArrayBinding(_sourceCode: SourceCode, _node: String /* ESTree.Node */) {
    // node = unwrapArrayExpression(node);
    //   if (node.type !== "Identifier") return null;
    //   let scope: Scope | null = sourceCode.getScope(node);
    //   while (scope !== null) {
    //     const variable = scope.set.get(node.name);
    //     if (variable !== undefined) return variable;
    //     scope = scope.upper;
    //   }
    //   return null;
}
// Original TypeScript signature (returns ).
pub fn arrayMethodTarget(_node: String /* ESTree.Node */) {
    // readonly name: string; readonly object: ESTree.Node
}
// Original TypeScript signature (returns boolean).
pub fn isKnownArrayExpression(_sourceCode: SourceCode, _node: String /* ESTree.Node */, _visited___new_Set_Variable___: String) {
    // node = unwrapArrayExpression(node);
    //   if (node.type === "ArrayExpression") return true;
    //   if (node.type === "CallExpression") {
    //     const method = arrayMethodTarget(node.callee);
    //     return (
    //       method !== null &&
    //       ["map", "filter", "flatMap", "slice", "concat", "toSorted", "toReversed", "toSpliced"].includes(method.name) &&
    //       isKnownArrayExpression(sourceCode, method.object, visited)
    //     );
    //   }
    //   if (node.type !== "Identifier") return false;
    //   const variable = resolveArrayBinding(sourceCode, node);
    //   if (variable === null || visited.has(variable)) return false;
    //   visited.add(variable);
    //   if (variable.references.some(reference => reference.isWrite() && !reference.init)) return false;
    //   for (const identifier of variable.identifiers) {
    //     const annotation = identifier.typeAnnotation?.typeAnnotation;
    //     if (annotation !== undefined) return isArrayAnnotation(annotation);
    //   }
    //   for (const definition of variable.defs) {
    //     if (
    //       definition.type === "Variable" && definition.node.type === "VariableDeclarator" &&
    //       definition.node.id.type === "Identifier" && definition.node.init !== null &&
    //       definition.node.parent.type === "VariableDeclaration" && definition.node.parent.kind === "const"
    //     ) {
    //       return isKnownArrayExpression(sourceCode, definition.node.init, visited);
    //     }
    //   }
    //   return false;
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Unwrap syntax-only wrappers when inspecting array methods and accumulator references. */


/** Resolve a local binding by scope, not by identifier spelling. */


/** Read static method names, including computed string literals, without evaluating expressions. */
 | null {
  node = unwrapArrayExpression(node);
  if (node.type !== "MemberExpression") return null;
  const property = node.property;
  if (!node.computed && property.type === "Identifier") {
    return { name: property.name, object: node.object };
  }
  if (node.computed && property.type === "Literal" && typeof property.value === "string") {
    return { name: property.value, object: node.object };
  }
  return null;
}

function isArrayAnnotation(type: ESTree.TSType): boolean {
  if (type.type === "TSArrayType" || type.type === "TSTupleType") return true;
  if (type.type === "TSParenthesizedType") return isArrayAnnotation(type.typeAnnotation);
  if (type.type === "TSTypeOperator" && type.operator === "readonly") {
    return isArrayAnnotation(type.typeAnnotation);
  }
  return (
    type.type === "TSTypeReference" && type.typeName.type === "Identifier" &&
    (type.typeName.name === "Array" || type.typeName.name === "ReadonlyArray")
  );
}

/** Recognize local array evidence; unknown receivers and iterator pipelines are deliberately excluded. */"#;
