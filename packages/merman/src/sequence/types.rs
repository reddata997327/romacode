//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/sequence/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

// Original imports (mapped to crate modules):
//   import type { BorderStyle } from "@romatui/core"

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceParticipant {
    pub id: String,
    pub label: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceParticipantGroup {
    pub label: String,
    pub participantIds: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceMessage {
    pub from: String,
    pub to: String,
    pub label: String,
    pub style: String /* "solid" | "dashed" */,
    pub head: Option<SequenceArrowHead>,
    pub number: Option<f64>,
    pub activate: Option<String>,
    pub deactivate: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum SequenceArrowHead {
    Open,
    Cross,
    Async,
}
impl SequenceArrowHead {
    pub fn as_str(&self) -> &'static str {
        match self {
            SequenceArrowHead::Open => "open",
            SequenceArrowHead::Cross => "cross",
            SequenceArrowHead::Async => "async",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceNote {
    pub over: Vec<String>,
    pub label: String,
    pub position: Option<String /* "over" | "left" | "right" */>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceActivation {
    pub participant: String,
    pub active: bool,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceFragment {
    pub kind: String /* "alt" | "else" | "loop" | "end" */,
    pub label: String,
}
pub type SequenceStep = String /* | { type: "message" */; // original: type SequenceStep = | { type: "message"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceDiagram {
    pub participants: Vec<SequenceParticipant>,
    pub messages: Vec<SequenceMessage>,
    pub steps: Vec<SequenceStep>,
    pub groups: Vec<SequenceParticipantGroup>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SequenceDiagramRenderOptions {
    pub compact: Option<bool>,
    pub minParticipantGap: Option<f64>,
    pub fragmentBorderStyle: Option<BorderStyle>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum MessageStyle {
    Request,
    Response,
}
impl MessageStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            MessageStyle::Request => "request",
            MessageStyle::Response => "response",
        }
    }
}
pub type FadeStyle = String /* `${MessageStyle}Fade${1 | 2 | 3 | 4 | 5}` */; // original: type FadeStyle = `${MessageStyle}Fade${1 | 2 | 3 | 4 | 5}`
pub type LifelineRampStyle = String /* `lifelineRamp${1 | 2 | 3}` */; // original: type LifelineRampStyle = `lifelineRamp${1 | 2 | 3}`
pub type SequenceCellStyle = String /* | "participant"
  | "lifeline"
  | "group"
  | MessageStyle
  | FadeStyle
  | LifelineRampStyle
  | "fragment"
  | "fragmentLabel"
  | "note"
  | "noteBadge" */; // original: type SequenceCellStyle = | "participant"
  | "lifeline"
  | "group"
  | MessageStyle
  | FadeStyle
  | LifelineRampStyle
  | "fragment"
  | "fragmentLabel"
  | "note"
  | "noteBadge"

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"message: SequenceMessage }
  | { type: "note"; note: SequenceNote }
  | { type: "activation"; activation: SequenceActivation }
  | { type: "fragment"; fragment: SequenceFragment }"#;
