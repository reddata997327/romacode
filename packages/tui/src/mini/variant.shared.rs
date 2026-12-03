//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/mini/variant.shared.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createSession, sessionVariant, type RunSession, type SessionMessages } from "./session.shared"
//   import type { RunInput, RunProvider } from "./types"
//   import { cycleModelVariant, normalizeModelVariant } from "../model-preference"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn modelInfo(_providers: Vec<RunProvider>, _model: String /* NonNullable<RunInput["model"]> */) {
    // const provider = providers?.find((item) => item.id === model.providerID)
    //   return {
    //     provider: provider?.name ?? model.providerID,
    //     model: provider?.models[model.modelID]?.name ?? model.modelID,
    //   }
}
// Original TypeScript signature (returns string).
pub fn formatModelLabel(_model: String /* NonNullable<RunInput["model"]> */, _variant: String, _providers: Vec<RunProvider>) {
    // const names = modelInfo(providers, model)
    //   const label = variant ? ` · ${variant}` : ""
    //   return `${names.model} · ${names.provider}${label}`
}
// Original TypeScript signature (returns string | undefined).
pub fn cycleVariant(_current: String, _variants: Vec<String>) {
    // return cycleModelVariant(current, variants)
}
// Original TypeScript signature (returns string | undefined).
pub fn pickVariant(_model: String /* RunInput["model"] */, _input: String /* RunSession | SessionMessages */) {
    // return sessionVariant(Array.isArray(input) ? createSession(input) : input, model)
}
// Original TypeScript signature (returns string | undefined).
pub fn resolveVariant(_input: String, _session: String, _saved: String, _variants: Vec<String>) {
    // if (input !== undefined) {
    //     return normalizeModelVariant(input)
    //   }
    //
    //   return fitVariant(session, variants) ?? fitVariant(saved, variants)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Model variant resolution and persistence.
//
// Variants are provider-specific reasoning effort levels (e.g., "high", "max").
// Resolution priority: CLI --variant flag > valid session history > saved preference.
//
// The saved variant persists across sessions in ~/.local/state/romacode/model.json
// so your last-used variant sticks. Cycling (ctrl+t) updates both the active
// variant and the persisted file.











function fitVariant(value: string | undefined, variants: string[]): string | undefined {
  const normalized = normalizeModelVariant(value)
  return normalized && (variants.length === 0 || variants.includes(normalized)) ? normalized : undefined
}

// Picks the active variant. CLI flag wins, then valid session history, then the
// saved preference. Saved and session values are dropped when the provider no
// longer offers them."#;
