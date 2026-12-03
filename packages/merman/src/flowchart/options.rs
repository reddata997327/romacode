//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/options.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { BorderStyle } from "@romatui/core"
//   import type { FlowchartDirection } from "./types.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartDiagramRenderOptions {
    pub compact: Option<bool>,
    pub direction: Option<FlowchartDirection>,
    pub borderStyle: Option<BorderStyle>,
    pub minNodeGap: Option<f64>,
    pub minRankGap: Option<f64>,
    pub layoutMaxWidth: Option<f64>,
}
