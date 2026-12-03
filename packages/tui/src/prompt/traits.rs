//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/prompt/traits.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { EditorTraits } from "@romatui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum PromptMode {
    Normal,
    Shell,
}
impl PromptMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            PromptMode::Normal => "normal",
            PromptMode::Shell => "shell",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PromptTraitsInput {
    pub mode: PromptMode,
    pub autocompleteVisible: bool,
}
pub type PromptTraits = String /* EditorTraits & {
  owner: "romacode"
  role: "prompt"
} */; // original: type PromptTraits = EditorTraits & {
  owner: "romacode"
  role: "prompt"
}
// Original TypeScript signature (returns PromptTraits).
pub fn computePromptTraits(_input: PromptTraitsInput) {
    // const capture =
    //     input.mode === "normal"
    //       ? input.autocompleteVisible
    //         ? (["escape", "navigate", "submit", "tab"] as const)
    //         : (["tab"] as const)
    //       : undefined
    //   return {
    //     capture,
    //     status: input.mode === "shell" ? "SHELL" : undefined,
    //     owner: "romacode",
    //     role: "prompt",
    //   }
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** The managed textarea keymap owns `suspend`; these traits only describe capture and status. */"#;
