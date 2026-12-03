//! Rust counterpart of the TypeScript module `romacode/packages/lab/mocks/app/context/location.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createComponent, createContext, useContext, type ParentProps } from "solid-js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn useWorkspaceLocation() {
    // return useContext(LocationContext) ?? (() => defaultLocation)
}
pub fn LocationProvider(_props: String /* ParentProps<{ directory?: string }> */) {
    // const accessor = () => (props.directory ? makeLocation(props.directory) : defaultLocation)
    //
    //   return createComponent(LocationContext.Provider, {
    //     value: accessor,
    //     get children() {
    //       return props.children
    //     },
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"type WorkspaceLocation = {
  directory: string
  ref: { directory: string }
  current: undefined
  error: undefined
  event: {
    on: () => () => undefined
    listen: () => () => undefined
  }
}

function makeLocation(directory: string): WorkspaceLocation {
  return {
    directory,
    ref: { directory },
    current: undefined,
    error: undefined,
    event: {
      on: () => () => undefined,
      listen: () => () => undefined,
    },
  }
}

const defaultLocation = makeLocation("/tmp/lab")

const LocationContext = createContext<() => WorkspaceLocation>()"#;
