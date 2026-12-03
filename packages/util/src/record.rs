//! Rust counterpart of the TypeScript module `romacode/packages/util/src/record.ts`.
//!
//! Original imports: none (module-local only).

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Opaque JSON value used as the runtime `unknown` stand-in.
#[derive(Debug, Clone, Default, PartialEq)]
pub enum JsonValue {
    #[default]
    Null,
    Bool(bool),
    Number(f64),
    String(String),
    Array(Vec<JsonValue>),
    Object(Vec<(String, JsonValue)>),
}

/// Plain-record narrowing. Excludes arrays so JSON object checks don't accept
/// tuples as key/value bags.
pub fn is_record(value: &JsonValue) -> bool {
    matches!(value, JsonValue::Object(_))
}

/// Convenience constructor used where the original builds `Record<string, unknown>` objects.
pub fn record(entries: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Object(entries.into_iter().map(|(k, v)| (k.to_string(), v)).collect())
}
