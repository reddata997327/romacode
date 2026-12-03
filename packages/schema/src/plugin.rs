//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/plugin.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema } from "effect"
//   import { ephemeral, inventory } from "./event.js"
//   import { optional } from "./schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const ID_SOURCE: &str = r#"Schema.String.pipe(Schema.brand("Plugin.ID"), Schema.annotate({ identifier: "Plugin.ID" }))"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ID = String /* typeof ID.Type */; // original: type ID = typeof ID.Type
pub const Source_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ type: Schema.Literal("builtin") }),
  Schema.Struct({
    type: Schema.Literal("package"),
    target: Schema.String,
    version: Schema.String.pipe(optional),
    outdated: Schema.Literal(true).pipe(optional),
    updating: Schema.Literal(true).pipe(optional),
  }),
  Schema.Struct({ type: Schema.Literal("local"), path: Schema.String }),
  Schema.Struct({ type: Schema.Literal("sdk") }),
]).annotate({ identifier: "Plugin.Source" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Source = String /* typeof Source.Type */; // original: type Source = typeof Source.Type
pub const Features_SOURCE: &str = r#"Schema.Struct({
  server: Schema.Literal(true).pipe(optional),
  tui: Schema.Literal(true).pipe(optional),
  rpc: Schema.Literal(true).pipe(optional),
  /** The package exports `./gui-experimental`, the GUI bundle the desktop app loads. */
  gui: Schema.Literal(true).pipe(optional),
}).annotate({ identifier: "Plugin.Features" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Features = String /* typeof Features.Type */; // original: type Features = typeof Features.Type
pub type GuiBundle = String; // original interface had only unsupported members
pub const GuiBundle_SOURCE: &str = r#"Schema.Struct({
  /** The bundle's CommonJS code. */
  code: Schema.String,
  /** An opaque value that changes whenever the plugin, its options or its bundle change. */
  revision: Schema.String,
  /** The plugin's options from its `romacode.json` entry, as its server entry receives them. */
  options: Schema.Record(Schema.String, Schema.Json),
}).annotate({ identifier: "Plugin.GuiBundle" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const State_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ status: Schema.Literal("active") }),
  Schema.Struct({ status: Schema.Literal("failed"), error: Schema.String, ref: Schema.String.pipe(optional) }),
]).annotate({ identifier: "Plugin.State" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type State = String /* typeof State.Type */; // original: type State = typeof State.Type
pub type Info = String; // original interface had only unsupported members
pub const Info_SOURCE: &str = r#"Schema.Struct({
  id: ID.pipe(optional),
  source: Source,
  features: Features,
  state: State,
}).annotate({ identifier: "Plugin.Info" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const Event_SOURCE: &str = r#"{ Updated, Definitions: inventory(Updated) }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** A plugin's prebuilt CommonJS `./gui-experimental` bundle. */


const Updated = ephemeral({
  type: "plugin.updated",
  schema: {},
})"#;
