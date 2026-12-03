//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/util/model.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn parse(_value: String) {
    // const [providerID, ...modelID] = value.split("/")
    //   return { providerID, modelID: modelID.join("/") }
}
pub fn formatRef(_model: String /* { providerID: string; id: string; variant?: string } */) {
    // return [model.providerID, model.id, model.variant].filter((value) => value !== undefined).join("/")
}
// (translation of export `switchLabel` fell back to source preservation: ';')
pub const SWITCHLABEL_ORIGINAL: &str = r#"export function switchLabel(
  model: { providerID: string;"#;

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"id: string; variant?: string },
  models?: readonly {
    providerID: string
    id: string
    name: string
    experimental?: { speed?: { base: string; id: string } }
  }[],
  previous?: { providerID: string; id: string; variant?: string },
) {
  if (previous?.providerID === model.providerID && previous.id === model.id)
    return `Switched variant to ${model.variant ?? "default"}`
  const find = (ref: { providerID: string; id: string }) =>
    models?.find((item) => item.providerID === ref.providerID && item.id === ref.id)
  const info = find(model)
  if (info === undefined) return `Switched model to ${formatRef(model)}`
  // A model's faster and slower speeds are models of their own ("gpt-5.5-fast"), so moving between them is a
  // change of speed.
  const before = previous?.providerID === model.providerID ? find(previous) : undefined
  if (before && (before.experimental?.speed?.base ?? before.id) === (info.experimental?.speed?.base ?? info.id))
    return `Switched speed to ${info.experimental?.speed?.id ?? "standard"}`
  const variant = model.variant && model.variant !== "default" ? ` (${model.variant})` : ""
  return `Switched model to ${info.name}${variant}`
}"#;
