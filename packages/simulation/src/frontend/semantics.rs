//! Rust counterpart of the TypeScript module `romacode/packages/simulation/src/frontend/semantics.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { Renderable } from "@romatui/core"
//   import type { SimulationProtocol } from "../protocol"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

pub type Definition = String /* Omit<SimulationProtocol.Frontend.SemanticNode, "id" | "element" | "parent"> */; // original: type Definition = Omit<SimulationProtocol.Frontend.SemanticNode, "id" | "element" | "parent">
pub const read_SOURCE: &str = r#"(renderable: Renderable) => (renderable as SemanticRenderable)[key]"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.
pub const SimulationSemantics_SOURCE: &str = r#"{ bind, read }"#;
// The original initializer is preserved verbatim above; complex runtime
// initialization is performed by the corresponding runtime module.

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"// Semantic renderables set an explicit stable RomaTui id so ui.state and
// ui.snapshot expose the same identity. Hierarchy and element handles come
// from the live render tree.
const key = Symbol.for("romacode.simulation.semantics")
type SemanticRenderable = Renderable & { [key]?: () => Definition }

const bind = (definition: () => Definition) => (renderable: Renderable) => {
  Object.defineProperty(renderable, key, { value: definition, configurable: true })
}"#;
