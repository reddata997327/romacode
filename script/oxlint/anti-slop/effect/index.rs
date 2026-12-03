//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/effect/index.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { eslintCompatPlugin } from "@oxlint/plugins";
//   import { noManualEffectErrorTagRule } from "./rules/no-manual-effect-error-tag.ts";
//   import { noManualTagComparisonRule } from "./rules/no-manual-tag-comparison.ts";
//   import { noManualTaggedConstructionRule } from "./rules/no-manual-tagged-construction.ts";
//   import { noServiceConstructorImportsRule } from "./rules/no-service-constructor-imports.ts";
//   import { preferEffectMatchRule } from "./rules/prefer-effect-match.ts";

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]


// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** Opt-in Oxlint rules for Effect service and Layer architecture. */
const antiSlopEffectPlugin = eslintCompatPlugin({
	meta: { name: "anti-slop-effect" },
	rules: {
		"no-manual-effect-error-tag": noManualEffectErrorTagRule,
		"no-manual-tag-comparison": noManualTagComparisonRule,
		"no-manual-tagged-construction": noManualTaggedConstructionRule,
		"no-service-constructor-imports": noServiceConstructorImportsRule,
		"prefer-effect-match": preferEffectMatchRule,
	},
});

export default antiSlopEffectPlugin;"#;
