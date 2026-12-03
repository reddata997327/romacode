//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/flowchart/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { DiagramAxis, DiagramBounds, DiagramDirection, DiagramPoint } from "../core/geometry.js"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum FlowchartDirection {
    Tb,
    Td,
    Bt,
    Lr,
    Rl,
}
impl FlowchartDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            FlowchartDirection::Tb => "TB",
            FlowchartDirection::Td => "TD",
            FlowchartDirection::Bt => "BT",
            FlowchartDirection::Lr => "LR",
            FlowchartDirection::Rl => "RL",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum FlowchartNodeShape {
    Box,
    Rounded,
    Database,
    Decision,
    Subroutine,
}
impl FlowchartNodeShape {
    pub fn as_str(&self) -> &'static str {
        match self {
            FlowchartNodeShape::Box => "box",
            FlowchartNodeShape::Rounded => "rounded",
            FlowchartNodeShape::Database => "database",
            FlowchartNodeShape::Decision => "decision",
            FlowchartNodeShape::Subroutine => "subroutine",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum FlowchartEdgeStyle {
    Thick,
    Dashed,
}
impl FlowchartEdgeStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            FlowchartEdgeStyle::Thick => "thick",
            FlowchartEdgeStyle::Dashed => "dashed",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartNode {
    pub id: String,
    pub label: String,
    pub shape: FlowchartNodeShape,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartEdge {
    pub from: String,
    pub to: String,
    pub label: String,
    pub style: Option<FlowchartEdgeStyle>,
    pub arrowhead: Option<String /* false */>,
    pub sourceArrowhead: Option<String /* true */>,
    pub orderOnly: Option<bool>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartSubgraph {
    pub id: String,
    pub label: String,
    pub nodeIds: Vec<String>,
    pub parentId: Option<String>,
    pub direction: Option<FlowchartDirection>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartDiagram {
    pub direction: FlowchartDirection,
    pub nodes: Vec<FlowchartNode>,
    pub edges: Vec<FlowchartEdge>,
    pub subgraphs: Option<Vec<FlowchartSubgraph>>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartNodeSize {
    pub width: f64,
    pub height: f64,
    pub lines: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartNodeBounds {
    pub id: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartSubgraphBounds {
    pub id: String,
    pub label: String,
    pub labelSide: String /* "top" | "bottom" */,
}
pub type FlowchartEndpointBounds = String /* FlowchartNodeBounds | FlowchartSubgraphBounds */; // original: type FlowchartEndpointBounds = FlowchartNodeBounds | FlowchartSubgraphBounds
pub type FlowchartPoint = DiagramPoint; // original: type FlowchartPoint = DiagramPoint
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FlowchartEdgeRoute {
    pub edge: FlowchartEdge,
    pub points: Vec<FlowchartPoint>,
    pub labelAxis: Option<DiagramAxis>,
    pub labelPoint: Option<FlowchartPoint>,
}
pub type FlowchartEdgeDirection = DiagramDirection; // original: type FlowchartEdgeDirection = DiagramDirection
