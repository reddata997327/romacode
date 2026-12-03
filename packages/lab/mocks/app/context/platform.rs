//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/app/context/platform.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Platform } from "../../../../app/src/runtime/platform/platform"
//   import { createComponent, createContext, useContext, type ParentProps } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn PlatformProvider(_props: String /* ParentProps<{ value: Platform }> */) {
    // return createComponent(Context.Provider, {
    //     value: props.value,
    //     get children() {
    //       return props.children
    //     },
    //   })
}
pub fn usePlatform() {
    // return useContext(Context)
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const value: Platform = {
  platform: "web",
  openExternal() {},
  restart: async () => {},
  notify: async () => {},
  fetch: globalThis.fetch.bind(globalThis),
}

const Context = createContext<Platform>(value)"#;
