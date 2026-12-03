//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/shared/function-parameters.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ESTree, SourceCode } from "@oxlint/plugins";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type FunctionParameter = String /* ESTree.ParamPattern */; // original: type FunctionParameter = ESTree.ParamPattern
// Original TypeScript signature (returns boolean).
pub fn containsUnknownType(_type: String /* ESTree.TSType */) {
    // if (type.type === "TSUnknownKeyword") return true;
    // 	if (type.type === "TSParenthesizedType") return containsUnknownType(type.typeAnnotation);
    // 	return type.type === "TSUnionType" && type.types.some(containsUnknownType);
}
// Original TypeScript signature (returns ESTree.TSTypeAnnotation | null | undefined).
pub fn functionParameterTypeAnnotation(_parameter: FunctionParameter) {
    // if (parameter.type === "TSParameterProperty") {
    // 		return functionParameterTypeAnnotation(parameter.parameter);
    // 	}
    // 	if (parameter.type === "RestElement") {
    // 		return parameter.typeAnnotation ?? functionParameterTypeAnnotation(parameter.argument);
    // 	}
    // 	if (parameter.type === "AssignmentPattern") {
    // 		return parameter.typeAnnotation ?? functionParameterTypeAnnotation(parameter.left);
    // 	}
    // 	return parameter.typeAnnotation;
}
// Original TypeScript signature (returns string).
pub fn functionParameterBindingName(_parameter: FunctionParameter, _sourceCode: SourceCode) {
    // if (parameter.type === "TSParameterProperty") {
    // 		return functionParameterBindingName(parameter.parameter, sourceCode);
    // 	}
    // 	if (parameter.type === "AssignmentPattern") {
    // 		return functionParameterBindingName(parameter.left, sourceCode);
    // 	}
    // 	if (parameter.type === "RestElement") {
    // 		return functionParameterBindingName(parameter.argument, sourceCode);
    // 	}
    // 	if (parameter.type === "Identifier") return parameter.name;
    //
    // 	const sourceText = sourceCode.getText(parameter);
    // 	const annotationStart = parameter.typeAnnotation?.start;
    // 	return annotationStart === undefined
    // 		? sourceText
    // 		: sourceText.slice(0, annotationStart - parameter.start).trimEnd();
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Return whether a type is or contains TypeScript's absorbing unknown top type. */


/** Return the TypeScript annotation attached to a function parameter or its wrapped binding. */


/** Return only a function parameter's local binding, excluding its annotation and default value. */"#;
