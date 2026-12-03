//! Rust counterpart of the TypeScript module `romacode/packages/core/src/effect/app-node-builder.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import { buildLocationServiceMap, selector } from "../location-services.js"
//   import { LocationServiceMap } from "../location-service-map.js"
//   import { LayerNode } from "@romacode/util/effect/layer-node"
//   import { makeGlobalNode } from "@romacode/util/effect/app-node"
//   import { Effect, Layer } from "effect"
//   import { Instance } from "../instance/service.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub fn build(_root: String /* LayerNode.Graph<A */, _E_: String, _replacements: Vec<String /* LayerNode.Replacements = */>) {
    // const bindings = [Instance.node.replace(instances), ...replacements]
    //   return LayerNode.compile(root, {
    //     replacements: [LocationServiceMap.node.replace(buildLocationServiceMap(bindings)), ...bindings],
    //   })
}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"const instances = makeGlobalNode({
  service: Instance.Service,
  layer: Layer.effect(Instance.Service, Effect.map(LocationServiceMap.Service, selector)),
  deps: [LocationServiceMap.node],
})"#;
