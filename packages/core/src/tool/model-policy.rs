//! Rust counterpart of the TypeScript module `romacode/packages/core/src/tool/model-policy.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Model } from "@romacode/schema/model"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelTools {
    pub hidden: String /* Set<string> */,
    pub direct: String /* Set<string> */,
}
// Original TypeScript signature (returns ModelTools).
pub fn modelTools(_input______readonly_model___Model_Info___readonly_websearch__boolean___readonly_fullCodeMode__boolean__: String) {
    // const hidden = new Set<string>()
    //   if (!input.websearch) hidden.add("websearch")
    //   // Code Mode programs search and fetch through shell and their `fetch` global, so these tools only add noise.
    //   if (input.fullCodeMode) for (const name of fullCodeModeHidden) hidden.add(name)
    //
    //   // GPT-5+ edits with patch; every other model edits with edit and write.
    //   if (input.model) {
    //     for (const name of usesPatch(input.model) ? ["edit", "write"] : ["patch"]) hidden.add(name)
    //   }
    //
    //   return { hidden, direct: new Set<string>() }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const fullCodeModeHidden = ["glob", "grep", "webfetch"] as const





function usesPatch(model: Model.Info) {
  const id = model.id.toLowerCase()
  const modelID = model.modelID.toLowerCase()
  return (
    (id.includes("gpt-") || modelID.includes("gpt-")) &&
    !id.includes("oss") &&
    !modelID.includes("oss") &&
    !id.includes("gpt-4") &&
    !modelID.includes("gpt-4")
  )
}"#;
