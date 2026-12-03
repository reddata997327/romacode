//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/provider.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema, Struct } from "effect"
//   import { Money } from "../money.js"
//   import { Capabilities, Compatibility, Family, ID, Model, Type, VariantID } from "../model.js"
//   import { ProviderCompatibility } from "../model-compatibility.js"
//   import { Provider } from "../provider.js"
//   import { optional } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Settings_SOURCE: &str = r#"Schema.StructWithRest(Schema.Struct(Provider.Settings.schema.fields), [
  Schema.Record(Schema.String, Schema.UndefinedOr(Schema.Json)),
]).annotate({ identifier: "Config.Provider.Settings" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Settings = String /* typeof Settings.Type */; // original: type Settings = typeof Settings.Type
pub const ModelSettings_SOURCE: &str = r#"Schema.StructWithRest(Schema.Struct(Model.Settings.schema.fields), [
  Schema.Record(Schema.String, Schema.UndefinedOr(Schema.Json)),
]).annotate({ identifier: "Config.Model.Settings" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type ModelSettings = String /* typeof ModelSettings.Type */; // original: type ModelSettings = typeof ModelSettings.Type
pub const Overlays_SOURCE: &str = r#"{
  settings: Settings.pipe(optional),
  headers: Schema.Record(Schema.String, Schema.String).pipe(optional),
  body: JsonRecord.pipe(optional),
}"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
#[derive(Debug, Clone, Default)]
pub struct Request {
}

impl Request {
}
pub const Reasoning_SOURCE: &str = r#"Schema.Union([
  Schema.Struct({ supported: Schema.Literal(false) }),
  Schema.Struct({
    supported: Schema.Literal(true),
    toggle: Schema.Boolean.pipe(optional),
    effort: Schema.String.pipe(Schema.Array, optional),
    budget: Schema.Struct({
      min: Schema.Int.pipe(optional),
      max: Schema.Int.pipe(optional),
    }).pipe(optional),
  }),
]).annotate({ identifier: "Config.Model.Reasoning" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Reasoning = String /* typeof Reasoning.Type */; // original: type Reasoning = typeof Reasoning.Type
#[derive(Debug, Clone, Default)]
pub struct Info {
}

impl Info {
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const JsonRecord = Schema.Record(Schema.String, Schema.Json)

const ModelOverlays = {
  settings: ModelSettings.pipe(optional),
  headers: Schema.Record(Schema.String, Schema.String).pipe(optional),
  body: JsonRecord.pipe(optional),
}

) {}

class Cache extends Schema.Class<Cache>("Config.Model.Cost.Cache")({
  read: Money.USDPerMillionTokens.pipe(optional),
  write: Money.USDPerMillionTokens.pipe(optional),
}) {}

class Cost extends Schema.Class<Cost>("Config.Model.Cost")({
  tier: Schema.Struct({
    type: Schema.Literal("context"),
    size: Schema.Int,
  }).pipe(optional),
  input: Money.USDPerMillionTokens,
  output: Money.USDPerMillionTokens,
  cache: Cache.pipe(optional),
}) {}

class Limit extends Schema.Class<Limit>("Config.Model.Limit")({
  context: Schema.Int.pipe(optional),
  input: Schema.Int.pipe(optional),
  output: Schema.Int.pipe(optional),
}) {}

// models.dev v2's `capabilities.reasoning`. Romacode builds the model's variants from it; no control means none.
class ModelConfig extends Schema.Class<ModelConfig>("Config.Model")({
  modelID: ID.pipe(optional),
  type: Type.pipe(optional),
  family: Family.pipe(optional),
  name: Schema.String.pipe(optional),
  releaseDate: Schema.String.check(Schema.isPattern(/^\d{4}-\d{2}(-\d{2})?$/u))
    .annotate({ description: "Release date as YYYY-MM-DD or YYYY-MM" })
    .pipe(optional),
  compatibility: Compatibility.pipe(optional),
  package: Schema.String.pipe(optional),
  ...ModelOverlays,
  // Partial: unset fields fall back to the base model's capabilities, then the defaults.
  capabilities: Capabilities.mapFields((fields) => ({
    tools: optional(fields.tools),
    freeform: fields.freeform,
    input: optional(fields.input),
    output: optional(fields.output),
    temperature: fields.temperature,
    reasoning: Reasoning.pipe(optional),
  }))
    .annotate({ identifier: "Config.Model.Capabilities" })
    .pipe(optional),
  variants: Schema.Struct({
    id: VariantID,
    ...ModelOverlays,
    // The prompt cache belongs to the model, so a variant can't change it.
    settings: Schema.StructWithRest(
      Schema.Struct(Struct.omit(ModelSettings.schema.fields, ["cache"])),
      ModelSettings.records,
    )
      .annotate({ identifier: "Config.Model.VariantSettings" })
      .pipe(optional),
  }).pipe(Schema.Array, optional),
  cost: Schema.Union([Cost, Cost.pipe(Schema.Array)]).pipe(optional),
  disabled: Schema.Boolean.pipe(optional),
  limit: Limit.pipe(optional),
}) {}

) {}"#;
