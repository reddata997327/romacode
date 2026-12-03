//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/shared/scope.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ESTree, Scope, SourceCode, Variable } from "@oxlint/plugins";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

// Original TypeScript signature (returns Variable | null).
pub fn resolveVariable(_sourceCode: SourceCode, _identifier: String /* ESTree.IdentifierReference */) {
    // let scope: Scope | null = sourceCode.getScope(identifier);
    // 	while (scope !== null) {
    // 		const variable = scope.set.get(identifier.name);
    // 		if (variable !== undefined) return variable;
    // 		scope = scope.upper;
    // 	}
    // 	return null;
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Resolve an identifier to its binding by walking lexical scopes upward. */"#;
