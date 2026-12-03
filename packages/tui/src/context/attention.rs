//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/context/attention.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Attention } from "@romacode/plugin/tui/context"
//   import { useRenderer } from "@opentui/solid"
//   import { createContext, onCleanup, useContext, type ParentProps } from "solid-js"
//   import { createTuiAttention } from "../attention"
//   import { useConfig } from "../config"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn AttentionProvider(_props: ParentProps) {
    // const config = useConfig()
    //   const attention = createTuiAttention({
    //     renderer: useRenderer(),
    //     config: config.data,
    //   })
    //   onCleanup(() => attention.dispose())
    //   return <AttentionContext.Provider value={attention}>{props.children}</AttentionContext.Provider>
}
pub fn useAttention() {
    // const attention = useContext(AttentionContext)
    //   if (!attention) throw new Error("AttentionProvider is missing")
    //   return attention
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const AttentionContext = createContext<Attention>()"#;
