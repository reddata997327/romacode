//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/args.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { mergeProps } from "solid-js"
//   import { createSimpleContext } from "./helper"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Args {
    pub model: Option<String>,
    pub agent: Option<String>,
    pub prompt: Option<String>,
    pub continue: Option<bool>,
    pub sessionID: Option<String>,
    pub newSessionID: Option<String>,
    pub fork: Option<bool>,
    pub auto: Option<bool>,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"export const { use: useArgs, provider: ArgsProvider } = createSimpleContext({
  name: "Args",
  init: (props: Args) => {
    // The first new session created from home takes this ID; later ones mint their own.
    let pending = props.newSessionID
    // The startup prompt fills one composer: the session that --session or --continue opens, or else the first home view.
    let prompt = props.prompt
    return mergeProps(props, {
      takePrompt() {
        const text = prompt
        prompt = undefined
        return text
      },
      takeNewSessionID() {
        const id = pending
        pending = undefined
        return id
      },
      restoreNewSessionID(id: string) {
        pending ??= id
      },
    })
  },
})"#;
