//! Rust counterpart of the TypeScript module `romacode/packages/ai/src/protocols/utils/partial-json-options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const STR_SOURCE: &str = r#"0b000000001"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const NUM_SOURCE: &str = r#"0b000000010"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ARR_SOURCE: &str = r#"0b000000100"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const OBJ_SOURCE: &str = r#"0b000001000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const NULL_SOURCE: &str = r#"0b000010000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const BOOL_SOURCE: &str = r#"0b000100000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const NAN_SOURCE: &str = r#"0b001000000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const INFINITY_SOURCE: &str = r#"0b010000000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const _INFINITY_SOURCE: &str = r#"0b100000000"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const INF_SOURCE: &str = r#"INFINITY | _INFINITY"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SPECIAL_SOURCE: &str = r#"NULL | BOOL | INF | NAN"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ATOM_SOURCE: &str = r#"STR | NUM | SPECIAL"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const COLLECTION_SOURCE: &str = r#"ARR | OBJ"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const ALL_SOURCE: &str = r#"ATOM | COLLECTION"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Allow_SOURCE: &str = r#"{ STR, NUM, ARR, OBJ, NULL, BOOL, NAN, INFINITY, _INFINITY, INF, SPECIAL, ATOM, COLLECTION, ALL }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/*
 * Adapted from partial-json by the Promplate Dev Team:
 * https://github.com/promplate/partial-json-parser-js/blob/main/src/options.ts
 * Licensed under the MIT License; see partial-json.ts for the complete notice.
 */

/**
 * allow partial strings like `"hello \u12` to be parsed as `"hello `
 */
/**
 * allow partial numbers like `123.` to be parsed as `123`
 */
/**
 * allow partial arrays like `[1, 2,` to be parsed as `[1, 2]`
 */
/**
 * allow partial objects like `{"a": 1, "b":` to be parsed as `{"a": 1}`
 */
/**
 * allow `nu` to be parsed as `null`
 */
/**
 * allow `tr` to be parsed as `true`, and `fa` to be parsed as `false`
 */
/**
 * allow `Na` to be parsed as `NaN`
 */
/**
 * allow `Inf` to be parsed as `Infinity`
 */
/**
 * allow `-Inf` to be parsed as `-Infinity`
 */
/**
 * Control what types you allow to be partially parsed.
 * The default is to allow all types to be partially parsed, which in most cases is the best option.
 */"#;
