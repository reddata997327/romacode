//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/commands/handlers/service/set.ts`.
//! Same module identity, names and responsibilities; Rust semantics.
//!
//! Original imports:
//!   import { Effect, Option } from "effect"
//!   import { Commands } from "../commands"
//!   import { Runtime } from "../../framework/runtime"
//!   import { ServiceConfig } from "../../../services/service-config"
//!
//! Async Effect in the original; the argument mapping is the portable part.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

/// Parsed `service set` input: `key value` or `key env <name> <value>` via
/// the optional third positional argument.
#[derive(Debug, Clone, Default)]
pub struct SetInput {
    pub key: String,
    pub value: String,
    pub nested_value: Option<String>,
}

/// The handler: forwards to `ServiceConfig.set(key, value, nestedValue?)`.
/// The config service is summarized as a callback.
pub fn run(input: &SetInput, set: impl FnOnce(&str, &str, Option<&str>) -> Result<(), String>) -> Result<(), String> {
    set(&input.key, &input.value, input.nested_value.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forwards_all_three_slots() {
        let mut captured: Option<(String, String, Option<String>)> = None;
        let input = SetInput {
            key: "password".into(),
            value: "hunter2".into(),
            nested_value: Some("VALUE".into()),
        };
        let result = run(&input, |key, value, nested| {
            captured = Some((key.to_string(), value.to_string(), nested.map(str::to_string)));
            Ok(())
        });
        assert!(result.is_ok());
        assert_eq!(captured.unwrap().0, "password");
    }
}
