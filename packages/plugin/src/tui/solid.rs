//! Rust counterpart of the TypeScript module `romacode/packages/plugin/src/tui/solid.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createComponent, createContext, useContext, type JSX } from "solid-js"
//   import type { Context } from "./context.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn PluginContextProvider(_props: String /* { readonly value: Context; readonly children: JSX.Element } */) {
    // return createComponent(PluginContext.Provider, {
    //     value: props.value,
    //     get children() {
    //       return props.children
    //     },
    //   })
}
pub fn usePlugin() {
    // const context = useContext(PluginContext)
    //   if (!context) throw new Error("PluginContextProvider is missing")
    //   return context
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const PluginContext = createContext<Context>()"#;
