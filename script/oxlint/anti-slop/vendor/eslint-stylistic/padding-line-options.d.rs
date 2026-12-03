//! Rust counterpart of the TypeScript module `romacode/script/oxlint/anti-slop/vendor/eslint-stylistic/padding-line-options.d.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum PaddingType {
    Any,
    Never,
    Always,
}
impl PaddingType {
    pub fn as_str(&self) -> &'static str {
        match self {
            PaddingType::Any => "any",
            PaddingType::Never => "never",
            PaddingType::Always => "always",
        }
    }
}
pub type StatementOption = String /* | StatementMatcher
  | [StatementMatcher, ...StatementMatcher[]] */; // original: type StatementOption = | StatementMatcher
  | [StatementMatcher, ...StatementMatcher[]]
pub type StatementMatcher = String /* | StatementType
  | SelectorOption */; // original: type StatementMatcher = | StatementType
  | SelectorOption
pub type StatementType = String /* | '*'
  | 'exports'
  | 'require'
  | 'directive'
  | 'iife'
  | 'block'
  | 'empty'
  | 'function'
  | 'ts-method'
  | 'break'
  | 'case'
  | 'class'
  | 'continue'
  | 'debugger'
  | 'default'
  | 'do'
  | 'for'
  | 'if'
  | 'import'
  | 'switch'
  | 'throw'
  | 'try'
  | 'while'
  | 'with'
  | 'cjs-export'
  | 'cjs-import'
  | 'enum'
  | 'interface'
  | 'function-overload'
  | 'block-like'
  | 'singleline-block-like'
  | 'multiline-block-like'
  | 'expression'
  | 'singleline-expression'
  | 'multiline-expression'
  | 'return'
  | 'singleline-return'
  | 'multiline-return'
  | 'export'
  | 'singleline-export'
  | 'multiline-export'
  | 'var'
  | 'singleline-var'
  | 'multiline-var'
  | 'let'
  | 'singleline-let'
  | 'multiline-let'
  | 'const'
  | 'singleline-const'
  | 'multiline-const'
  | 'using'
  | 'singleline-using'
  | 'multiline-using'
  | 'type'
  | 'singleline-type'
  | 'multiline-type' */; // original: type StatementType = | '*'
  | 'exports'
  | 'require'
  | 'directive'
  | 'iife'
  | 'block'
  | 'empty'
  | 'function'
  | 'ts-method'
  | 'break'
  | 'case'
  | 'class'
  | 'continue'
  | 'debugger'
  | 'default'
  | 'do'
  | 'for'
  | 'if'
  | 'import'
  | 'switch'
  | 'throw'
  | 'try'
  | 'while'
  | 'with'
  | 'cjs-export'
  | 'cjs-import'
  | 'enum'
  | 'interface'
  | 'function-overload'
  | 'block-like'
  | 'singleline-block-like'
  | 'multiline-block-like'
  | 'expression'
  | 'singleline-expression'
  | 'multiline-expression'
  | 'return'
  | 'singleline-return'
  | 'multiline-return'
  | 'export'
  | 'singleline-export'
  | 'multiline-export'
  | 'var'
  | 'singleline-var'
  | 'multiline-var'
  | 'let'
  | 'singleline-let'
  | 'multiline-let'
  | 'const'
  | 'singleline-const'
  | 'multiline-const'
  | 'using'
  | 'singleline-using'
  | 'multiline-using'
  | 'type'
  | 'singleline-type'
  | 'multiline-type'
pub type PaddingLineBetweenStatementsSchema0 = Vec<String /* {
  blankLine: PaddingType
  prev: StatementOption
  next: StatementOption
} */>; // original: type PaddingLineBetweenStatementsSchema0 = {
  blankLine: PaddingType
  prev: StatementOption
  next: StatementOption
}[]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SelectorOption {
    pub selector: String,
    pub lineMode: Option<String /* 'any' | 'singleline' | 'multiline' */>,
}
pub type PaddingLineBetweenStatementsRuleOptions = PaddingLineBetweenStatementsSchema0; // original: type PaddingLineBetweenStatementsRuleOptions = PaddingLineBetweenStatementsSchema0
pub type RuleOptions = PaddingLineBetweenStatementsRuleOptions; // original: type RuleOptions = PaddingLineBetweenStatementsRuleOptions
pub type MessageIds = String /* | 'unexpectedBlankLine'
  | 'expectedBlankLine' */; // original: type MessageIds = | 'unexpectedBlankLine'
  | 'expectedBlankLine'

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/* GENERATED, DO NOT EDIT DIRECTLY */

/* @checksum: 3QCTtOH6rJM5_AGJ58rGpeEaBEfaJz17MSCxWB4X_PU */"#;
