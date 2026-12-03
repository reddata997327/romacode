//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/shared/dictionary-types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { ESTree } from "@oxlint/plugins";
//   import {

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type UnsafeDictionary = String /* {
	readonly kind: "unsafe-dictionary" */; // original: type UnsafeDictionary = {
	readonly kind: "unsafe-dictionary"
pub type WideningTargetKind = String /* | "anonymous object"
	| "generic container"
	| "object"
	| "open dictionary"
	| "unknown" */; // original: type WideningTargetKind = | "anonymous object"
	| "generic container"
	| "object"
	| "open dictionary"
	| "unknown"
pub type WideningTarget = String /* {
	readonly kind: WideningTargetKind */; // original: type WideningTarget = {
	readonly kind: WideningTargetKind
pub type TypeEnvironment = String /* {
	readonly interfaces: ReadonlyMap<string, readonly ESTree.TSInterfaceDeclaration[]> */; // original: type TypeEnvironment = {
	readonly interfaces: ReadonlyMap<string, readonly ESTree.TSInterfaceDeclaration[]>
// Original TypeScript signature (returns TypeEnvironment).
pub fn createTypeEnvironment(_program: String /* ESTree.Program */, _visitorKeys: String /* Readonly<Record<string */, _readonly_string____: String) {
    // const interfaces = new Map<string, ESTree.TSInterfaceDeclaration[]>();
    //
    // 	for (const statement of program.body) {
    // 		const declaration = declaredStatement(statement);
    // 		if (declaration?.type !== "TSInterfaceDeclaration") continue;
    // 		const declarations = interfaces.get(declaration.id.name) ?? [];
    // 		declarations.push(declaration);
    // 		interfaces.set(declaration.id.name, declarations);
    // 	}
    //
    // 	return {
    // 		interfaces,
    // 		typeAliases: createTypeAliasEnvironment(program, visitorKeys),
    // 	};
}
// Original TypeScript signature (returns UnsafeDictionary | null).
pub fn classifyUnsafeDictionaryValue(_valueType: String /* ESTree.TSType */, _environment: TypeEnvironment) {
    // const unsafeValue = unsafeDirectValue(valueType, environment, new Map(), new Set());
    // 	return unsafeValue === null ? null : { kind: "unsafe-dictionary", unsafeValue };
}
// Original TypeScript signature (returns UnsafeDictionary | null).
pub fn classifyUnsafeDictionary(_type: String /* ESTree.TSType */, _environment: TypeEnvironment) {
    // for (const valueType of dictionaryValueTypes(type, environment, new Map(), new Set())) {
    // 		const unsafeValue = unsafeDirectValue(
    // 			valueType.type,
    // 			environment,
    // 			valueType.substitutions,
    // 			new Set(),
    // 		);
    // 		if (unsafeValue !== null) return { kind: "unsafe-dictionary", unsafeValue };
    // 	}
    // 	return null;
}
// Original TypeScript signature (returns WideningTarget | null).
pub fn classifyWideningTarget(_type: String /* ESTree.TSType */, _environment: TypeEnvironment) {
    // const unwrapped = unwrapTransparentType(type);
    // 	if (unwrapped.type === "TSUnknownKeyword") return { kind: "unknown" };
    // 	if (unwrapped.type === "TSObjectKeyword") return { kind: "object" };
    // 	if (unwrapped.type === "TSTypeLiteral") {
    // 		return unwrapped.members.some((member) => member.type === "TSIndexSignature")
    // 			? { kind: "open dictionary" }
    // 			: unwrapped.members.length > 0
    // 				? { kind: "anonymous object" }
    // 				: null;
    // 	}
    // 	if (unwrapped.type === "TSMappedType") return { kind: "open dictionary" };
    // 	if (unwrapped.type !== "TSTypeReference") return null;
    // 	const name = typeReferenceName(unwrapped);
    // 	if (name === null) return null;
    // 	if (TRANSPARENT_WRAPPERS.has(name) && isBuiltIn(name, unwrapped, environment)) {
    // 		const wrapped = unwrapped.typeArguments?.params[0];
    // 		return wrapped === undefined ? null : classifyWideningTarget(wrapped, environment);
    // 	}
    // 	if (name === "Record" && isBuiltIn(name, unwrapped, environment)) {
    // 		return hasBroadRecordKey(unwrapped, environment, new Map())
    // 			? { kind: "open dictionary" }
    // 			: null;
    // 	}
    // 	const alias = visibleTypeAlias(name, unwrapped, environment.typeAliases);
    // 	if (alias === null) return null;
    // 	if ((alias.typeParameters?.params.length ?? 0) > 0) {
    // 		const substitutions = aliasSubstitution(alias, unwrapped, new Map());
    // 		const resolved =
    // 			substitutions === null
    // 				? null
    // 				: classifyAliasBroadTarget(
    // 						alias.typeAnnotation,
    // 						environment,
    // 						substitutions,
    // 						new Set([name]),
    // 					);
    // 		return resolved?.kind === "open dictionary" ? { kind: "generic container" } : null;
    // 	}
    // 	const substitutions = aliasSubstitution(alias, unwrapped, new Map());
    // 	if (substitutions === null) return null;
    // 	const resolved = classifyAliasBroadTarget(
    // 		alias.typeAnnotation,
    // 		environment,
    // 		substitutions,
    // 		new Set([name]),
    // 	);
    // 	return resolved;
}
// Original TypeScript signature (returns boolean).
pub fn isPopulatedObjectExpression(_expression: String /* ESTree.Expression */) {
    // let current = expression;
    // 	while (
    // 		current.type === "ParenthesizedExpression" ||
    // 		current.type === "TSAsExpression" ||
    // 		current.type === "TSTypeAssertion" ||
    // 		current.type === "TSNonNullExpression"
    // 	) {
    // 		current = current.expression;
    // 	}
    // 	return current.type === "ObjectExpression" && current.properties.length > 0;
}
// Original TypeScript signature (returns boolean).
pub fn isKnownEvidenceExpression(_expression: String /* ESTree.Expression */) {
    // let current = expression;
    // 	while (
    // 		current.type === "ParenthesizedExpression" ||
    // 		current.type === "TSAsExpression" ||
    // 		current.type === "TSTypeAssertion" ||
    // 		current.type === "TSNonNullExpression" ||
    // 		current.type === "TSSatisfiesExpression"
    // 	) {
    // 		current = current.expression;
    // 	}
    // 	if (current.type === "ObjectExpression") return true;
    // 	return (
    // 		current.type === "ArrayExpression" ||
    // 		current.type === "ArrowFunctionExpression" ||
    // 		current.type === "ClassExpression" ||
    // 		current.type === "FunctionExpression" ||
    // 		current.type === "NewExpression" ||
    // 		current.type === "Literal" ||
    // 		current.type === "TemplateLiteral" ||
    // 		current.type === "UnaryExpression"
    // 	);
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const BUILT_INS = new Set([
	"Record",
	"Readonly",
	"Partial",
	"Required",
	"Pick",
	"Omit",
	"PropertyKey",
	"NonNullable",
]);
const TRANSPARENT_WRAPPERS = new Set(["Readonly", "Partial", "Required", "NonNullable"]);

type TypeAliasEnvironment = ReadonlyMap<string, ESTree.TSType>;

type ResolvedType = {
	readonly type: ESTree.TSType;
	readonly substitutions: TypeAliasEnvironment;
};


	readonly unsafeValue: "any" | "empty-object" | "object" | "union" | "unknown";
};




};


	readonly typeAliases: LexicalTypeAliasEnvironment;
};

function declaredStatement(statement: ESTree.Statement): ESTree.Node | null {
	return statement.type === "ExportNamedDeclaration" ||
		statement.type === "ExportDefaultDeclaration"
		? (statement.declaration ?? null)
		: statement;
}



function typeReferenceName(type: ESTree.TSTypeReference): string | null {
	return type.typeName.type === "Identifier" ? type.typeName.name : null;
}

function isBuiltIn(
	name: string,
	use: ESTree.Node,
	environment: TypeEnvironment,
): boolean {
	return (
		BUILT_INS.has(name) &&
		!hasVisibleTypeBinding(name, use, environment.typeAliases)
	);
}

function isUnappliedReferenceTo(type: ESTree.TSType, name: string): boolean {
	const unwrapped = unwrapTransparentType(type);
	return (
		unwrapped.type === "TSTypeReference" &&
		typeReferenceName(unwrapped) === name &&
		(unwrapped.typeArguments === null ||
			unwrapped.typeArguments === undefined ||
			unwrapped.typeArguments.params.length === 0)
	);
}

function unwrapTransparentType(type: ESTree.TSType): ESTree.TSType {
	let current = type;
	while (
		current.type === "TSParenthesizedType" ||
		(current.type === "TSTypeOperator" && current.operator === "readonly")
	) {
		current = current.typeAnnotation;
	}
	return current;
}

function isNeverType(type: ESTree.TSType): boolean {
	return unwrapTransparentType(type).type === "TSNeverKeyword";
}

function isEffectivelyEmptyMember(member: ESTree.TSSignature): boolean {
	return (
		member.type === "TSPropertySignature" &&
		member.optional === true &&
		member.typeAnnotation !== null &&
		member.typeAnnotation !== undefined &&
		isNeverType(member.typeAnnotation.typeAnnotation)
	);
}

function isEffectivelyEmptyTypeLiteral(type: ESTree.TSTypeLiteral): boolean {
	return type.members.length === 0 || type.members.every(isEffectivelyEmptyMember);
}

function isEffectivelyEmptyInterface(
	declarations: readonly ESTree.TSInterfaceDeclaration[],
): boolean {
	if (declarations.length !== 1) return false;
	const [type] = declarations;
	return (
		type !== undefined &&
		type.extends.length === 0 &&
		(type.body.body.length === 0 || type.body.body.every(isEffectivelyEmptyMember))
	);
}

function resolvedSubstitutionArgument(
	type: ESTree.TSType,
	base: TypeAliasEnvironment,
	resolving: ReadonlySet<string> = new Set(),
): ESTree.TSType {
	const unwrapped = unwrapTransparentType(type);
	if (unwrapped.type !== "TSTypeReference") return type;
	const name = typeReferenceName(unwrapped);
	if (name === null || resolving.has(name)) return type;
	const substitution = base.get(name);
	if (substitution === undefined) return type;
	const nextResolving = new Set(resolving);
	nextResolving.add(name);
	return resolvedSubstitutionArgument(substitution, base, nextResolving);
}

function aliasSubstitution(
	alias: ESTree.TSTypeAliasDeclaration,
	type: ESTree.TSTypeReference,
	base: TypeAliasEnvironment,
): TypeAliasEnvironment | null {
	const parameters = alias.typeParameters?.params ?? [];
	const arguments_ = type.typeArguments?.params ?? [];
	const next = new Map(base);
	for (const [index, parameter] of parameters.entries()) {
		const argument = arguments_[index] ?? parameter.default;
		if (argument === null || argument === undefined) return null;
		next.set(parameter.name.name, resolvedSubstitutionArgument(argument, next));
	}
	return next;
}

function unsafeDirectValue(
	type: ESTree.TSType,
	environment: TypeEnvironment,
	substitutions: TypeAliasEnvironment,
	resolvingAliases: ReadonlySet<string>,
): UnsafeDictionary["unsafeValue"] | null {
	const unwrapped = unwrapTransparentType(type);
	if (unwrapped.type === "TSUnknownKeyword") return "unknown";
	if (unwrapped.type === "TSAnyKeyword") return "any";
	if (unwrapped.type === "TSObjectKeyword") return "object";
	if (unwrapped.type === "TSTypeLiteral" && isEffectivelyEmptyTypeLiteral(unwrapped))
		return "empty-object";
	if (unwrapped.type === "TSUnionType") {
		return unwrapped.types.some(
			(member) => unsafeDirectValue(member, environment, substitutions, resolvingAliases) !== null,
		)
			? "union"
			: null;
	}
	if (unwrapped.type === "TSIntersectionType") {
		const unsafeMembers = unwrapped.types.map((member) =>
			unsafeDirectValue(member, environment, substitutions, resolvingAliases),
		);
		if (unsafeMembers.includes("any")) return "any";
		return unsafeMembers.length > 0 && unsafeMembers.every((member) => member !== null)
			? unsafeMembers[0]
			: null;
	}
	if (unwrapped.type !== "TSTypeReference") return null;
	const name = typeReferenceName(unwrapped);
	if (name === null) return null;
	if (TRANSPARENT_WRAPPERS.has(name) && isBuiltIn(name, unwrapped, environment)) {
		const wrapped = unwrapped.typeArguments?.params[0];
		return wrapped === undefined
			? null
			: unsafeDirectValue(wrapped, environment, substitutions, resolvingAliases);
	}
	const substitution = substitutions.get(name);
	if (substitution !== undefined) {
		return isUnappliedReferenceTo(substitution, name)
			? null
			: unsafeDirectValue(substitution, environment, substitutions, resolvingAliases);
	}
	const interfaceDeclarations = environment.interfaces.get(name);
	if (interfaceDeclarations !== undefined) {
		return isEffectivelyEmptyInterface(interfaceDeclarations) ? "empty-object" : null;
	}
	const alias = visibleTypeAlias(name, unwrapped, environment.typeAliases);
	if (alias === null || resolvingAliases.has(name)) return null;
	const nextSubstitutions = aliasSubstitution(alias, unwrapped, substitutions);
	if (nextSubstitution"#;
