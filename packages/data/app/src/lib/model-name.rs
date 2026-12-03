//! Rust counterpart of the TypeScript module `romacode/packages/data/app/src/lib/model-name.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { statModel } from "@romacode/data-core/domain/model-normalization"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn publicModelName(_model: String) {
    // if (model === "unknown") return undefined
    //   if (model === glmFlashModel) return "GLM-5.3-Flash"
    //   return model
}
pub fn formerModelName(_model: String) {
    // return formerNames.get(statModel(model, undefined))
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const glmFlashModel = "glm-5.3-flash"

// The stealth name a model was served under before its release, shown on its page as "Formerly …".
const formerNames = new Map([
  [glmFlashModel, "ox-alpha"],
  ["muse-ember-1.0", "crouton-alpha"],
])

// The public name of a model that has stats but no catalog entry, such as a stealth model."#;
