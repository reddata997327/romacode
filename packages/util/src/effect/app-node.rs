//! Rust counterpart of the TypeScript module `romacode/packages/util/src/effect/app-node.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { LayerNode } from "./layer-node.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub const tags_SOURCE: &str = r#"LayerNode.tags({
  location: ["global"],
  global: [],
})"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub type GlobalGraph = String /* never> = LayerNode.Graph<A, E, (typeof tags.values)["global"]> */; // original: type GlobalGraph = never> = LayerNode.Graph<A, E, (typeof tags.values)["global"]>
pub type LocationGraph = String /* never> = LayerNode.Graph<A, E, (typeof tags.values)["location" | "global"]> */; // original: type LocationGraph = never> = LayerNode.Graph<A, E, (typeof tags.values)["location" | "global"]>
pub const makeGlobalNode_SOURCE: &str = r#"tags.make("global")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const makeLocationNode_SOURCE: &str = r#"tags.make("location")"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
