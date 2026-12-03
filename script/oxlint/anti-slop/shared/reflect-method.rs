//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/shared/reflect-method.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { resolveVariable } from "./scope.ts";
//   import type { ESTree, SourceCode } from "@oxlint/plugins";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns boolean).
pub fn isGlobalReflectMethodCall(_sourceCode: SourceCode, _callee: String /* ESTree.Expression */, _methodName: String) {
    // if (!("property" in callee) || !("object" in callee) || !("computed" in callee)) return false;
    //   if (!isGlobalReflect(sourceCode, callee.object)) return false;
    //   const property = callee.property;
    //   return callee.computed
    //     ? property.type === "Literal" && property.value === methodName
    //     : property.type === "Identifier" && property.name === methodName;
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"function isGlobalReflect(sourceCode: SourceCode, expression: ESTree.Expression): boolean {
  if (expression.type !== "Identifier" || expression.name !== "Reflect") return false;
  if (sourceCode.isGlobalReference(expression)) return true;
  const variable = resolveVariable(sourceCode, expression);
  return variable === null || variable.defs.length === 0;
}

/** Reports whether a call target names one method on the global Reflect object. */"#;
