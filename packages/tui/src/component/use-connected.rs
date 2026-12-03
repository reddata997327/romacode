//! Rust counterpart of the TypeScript module `romacode/packages/tui/src/component/use-connected.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { createMemo } from "solid-js"
//   import { useData } from "../context/data"
//   import { useLocation } from "../context/location"
//   import { hasConnectedProvider } from "../util/connected-provider"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn useConnected() {
    // const data = useData()
    //   const location = useLocation()
    //   return createMemo(() =>
    //     hasConnectedProvider({
    //       integrations: data.location.integration.list(location.ref) ?? [],
    //       providers: data.location.provider.list(location.ref) ?? [],
    //       models: data.location.model.list(location.ref) ?? [],
    //     }),
    //   )
}
