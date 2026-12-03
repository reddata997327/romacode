//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/state/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { BorderStyle } from "@opentui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum StateDiagramDirection {
    Tb,
    Td,
    Bt,
    Lr,
    Rl,
}
impl StateDiagramDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            StateDiagramDirection::Tb => "TB",
            StateDiagramDirection::Td => "TD",
            StateDiagramDirection::Bt => "BT",
            StateDiagramDirection::Lr => "LR",
            StateDiagramDirection::Rl => "RL",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum StateDiagramArrowHeadStyle {
    Filled,
    Line,
}
impl StateDiagramArrowHeadStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            StateDiagramArrowHeadStyle::Filled => "filled",
            StateDiagramArrowHeadStyle::Line => "line",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramState {
    pub id: String,
    pub label: String,
    pub kind: String /* "state" | "start" | "end" | "choice" */,
    pub parentId: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramTransition {
    pub from: String,
    pub to: String,
    pub label: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramCompositeState {
    pub id: String,
    pub label: String,
    pub parentId: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramNote {
    pub target: String,
    pub position: String /* "left" | "right" */,
    pub lines: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagram {
    pub direction: StateDiagramDirection,
    pub states: Vec<StateDiagramState>,
    pub transitions: Vec<StateDiagramTransition>,
    pub composites: Vec<StateDiagramCompositeState>,
    pub notes: Vec<StateDiagramNote>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StateDiagramRenderOptions {
    pub direction: Option<StateDiagramDirection>,
    pub borderStyle: Option<BorderStyle>,
    pub arrowHeadStyle: Option<StateDiagramArrowHeadStyle>,
    pub minStateGap: Option<f64>,
    pub layoutMaxWidth: Option<f64>,
}
pub type NoteConnectorRampStyle = String /* `noteConnectorRamp${1 | 2 | 3}` */; // original: type NoteConnectorRampStyle = `noteConnectorRamp${1 | 2 | 3}`
pub type StateDepartureRampStyle = String /* `stateDepartureRamp${1 | 2 | 3}` */; // original: type StateDepartureRampStyle = `stateDepartureRamp${1 | 2 | 3}`
pub type BaseStateCellStyle = String /* | "state"
  | "stateBorder"
  | "composite"
  | "compositeLabel"
  | "transition"
  | "label"
  | "noteBorder"
  | "noteText"
  | "noteConnector"
  | "start"
  | "end"
  | "choice" */; // original: type BaseStateCellStyle = | "state"
  | "stateBorder"
  | "composite"
  | "compositeLabel"
  | "transition"
  | "label"
  | "noteBorder"
  | "noteText"
  | "noteConnector"
  | "start"
  | "end"
  | "choice"
pub type StateCellStyle = String /* BaseStateCellStyle | NoteConnectorRampStyle | StateDepartureRampStyle */; // original: type StateCellStyle = BaseStateCellStyle | NoteConnectorRampStyle | StateDepartureRampStyle
