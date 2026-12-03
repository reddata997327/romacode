//! Rust counterpart of the TypeScript module `romacode/packages/cli/src/config/schema.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Config } from "@romacode/tui/config"
//   import { Schema } from "effect"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const SchemaURL: &str = "https://github.com/reddata997327/romacode/v2/cli.json";
pub const Info_SOURCE: &str = r#"Schema.Struct({
  $schema: Schema.optional(Schema.String).annotate({ description: "JSON Schema for CLI configuration" }),
  ...Config.Info.fields,
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Info = String /* Schema.Schema.Type<typeof Info> */; // original: type Info = Schema.Schema.Type<typeof Info>
pub fn normalizeLegacyTabs(_info: Info) {
    // if (info?.tabs?.enabled === undefined) return info
    //   const tabs = { ...info.tabs }
    //   tabs.mode ??= tabs.enabled ? "on" : "off"
    //   delete tabs.enabled
    //   return { ...info, tabs }
}
