//! Rust counterpart of the TypeScript module `romacode/packages/core/src/machine/iroh-binding.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Endpoint, EndpointAddr, EndpointId } from "@number0/iroh"
//   import { createRequire } from "node:module"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Binding {
    pub Endpoint: String /* typeof Endpoint */,
    pub EndpointAddr: String /* typeof EndpointAddr */,
    pub EndpointId: String /* typeof EndpointId */,
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// The Iroh binding, an optional dependency with no build for some platforms (Intel Macs). The CLI build replaces this
// module per target with a `require` of that target's native package, or with `undefined` where there is none
// (`irohBindingPlugin` in packages/cli/script/build.ts). Elsewhere it is a `require` of a name held in a variable, as
// the file watcher's binding is, so other bundlers, such as the SDK's workerd build, leave the native module out.



const name = "@number0/iroh"

// Lazy: on workerd import.meta.url is undefined, so createRequire must not run at module scope.
export default async (): Promise<Binding | undefined> => createRequire(import.meta.url)(name)"#;
