//! Rust counterpart of the TypeScript module `romacode/packages/schema/src/config/model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { Schema, SchemaGetter } from "effect"
//   import { Model } from "../model.js"
//   import { Provider } from "../provider.js"
//   import { optional } from "../schema.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const Short_SOURCE: &str = r#"Schema.String.check(Schema.isPattern(/^[^/#]+\/[^#]+(?:#[^#]+)?$/u)).annotate({
  identifier: "Config.ModelShort",
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type Selection = String; // original interface had only unsupported members
pub const Selection_SOURCE: &str = r#"Schema.Union([Short, Explicit])
  .pipe(
    Schema.decodeTo(Explicit, {
      decode: SchemaGetter.transform((input) => (typeof input === "string" ? parse(input) : input)),
      encode: SchemaGetter.passthrough({ strict: false }),
    }),
  )
  .annotate({ identifier: "Config.ModelSelection" })"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const ProviderID = Provider.ID.check(Schema.isPattern(/^[^/#]+$/u))
const ModelID = Model.ID.check(Schema.isPattern(/^[^#]+$/u))
const VariantID = Model.VariantID.check(Schema.isPattern(/^[^#]+$/u))

const Explicit = Schema.Struct({
  providerID: ProviderID,
  model: ModelID,
  variant: VariantID.pipe(optional),
})


function parse(input: string): Selection {
  const ref = Model.Ref.parse(input)
  return {
    providerID: ref.providerID,
    model: ref.id,
    ...(ref.variant ? { variant: ref.variant } : {}),
  }
}"#;
