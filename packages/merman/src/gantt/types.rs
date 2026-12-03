//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/gantt/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum GanttTaskState {
    Task,
    Active,
    Critical,
    Done,
    Milestone,
}
impl GanttTaskState {
    pub fn as_str(&self) -> &'static str {
        match self {
            GanttTaskState::Task => "task",
            GanttTaskState::Active => "active",
            GanttTaskState::Critical => "critical",
            GanttTaskState::Done => "done",
            GanttTaskState::Milestone => "milestone",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GanttSection {
    pub label: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GanttTask {
    pub label: String,
    pub id: Option<String>,
    pub section: Option<GanttSection>,
    pub start: f64,
    pub end: f64,
    pub state: GanttTaskState,
}
pub type GanttEntry = String /* { type: "section" */; // original: type GanttEntry = { type: "section"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GanttDiagram {
    pub title: Option<String>,
    pub dateFormat: String,
    pub axisFormat: String,
    pub tasks: Vec<GanttTask>,
    pub entries: Vec<GanttEntry>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GanttDiagramRenderOptions {
    pub layoutMaxWidth: Option<f64>,
    pub style: Option<GanttRenderStyle>,
    pub track: Option<String /* "dots" | "line" */>,
    pub endpoints: Option<String /* "plain" | "points" */>,
    pub line: Option<GanttLineStyle>,
    pub labels: Option<GanttLabelLayout>,
    pub sections: Option<String /* "compact" | "spaced" */>,
    pub trackTone: Option<GanttTrackTone>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum GanttRenderStyle {
    Rail,
    Block,
    Capsule,
    Points,
    Track,
}
impl GanttRenderStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            GanttRenderStyle::Rail => "rail",
            GanttRenderStyle::Block => "block",
            GanttRenderStyle::Capsule => "capsule",
            GanttRenderStyle::Points => "points",
            GanttRenderStyle::Track => "track",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum GanttLineStyle {
    Heavy,
    Thin,
    Double,
    Dashed,
}
impl GanttLineStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            GanttLineStyle::Heavy => "heavy",
            GanttLineStyle::Thin => "thin",
            GanttLineStyle::Double => "double",
            GanttLineStyle::Dashed => "dashed",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum GanttLabelLayout {
    Right,
    Left,
    Tree,
}
impl GanttLabelLayout {
    pub fn as_str(&self) -> &'static str {
        match self {
            GanttLabelLayout::Right => "right",
            GanttLabelLayout::Left => "left",
            GanttLabelLayout::Tree => "tree",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum GanttTrackTone {
    Medium,
    Dim,
    Faint,
}
impl GanttTrackTone {
    pub fn as_str(&self) -> &'static str {
        match self {
            GanttTrackTone::Medium => "medium",
            GanttTrackTone::Dim => "dim",
            GanttTrackTone::Faint => "faint",
        }
    }
}
pub type GanttBaseCellStyle = String /* "title" | "axis" | "section" | GanttTaskState */; // original: type GanttBaseCellStyle = "title" | "axis" | "section" | GanttTaskState
#[derive(Debug, Clone, PartialEq)]
pub enum GanttTrackCellStyle {
    Trackmedium,
    Trackdim,
    Trackfaint,
}
impl GanttTrackCellStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            GanttTrackCellStyle::Trackmedium => "trackMedium",
            GanttTrackCellStyle::Trackdim => "trackDim",
            GanttTrackCellStyle::Trackfaint => "trackFaint",
        }
    }
}
pub type GanttCellStyle = String /* GanttBaseCellStyle | GanttTrackCellStyle */; // original: type GanttCellStyle = GanttBaseCellStyle | GanttTrackCellStyle

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"section: GanttSection } | { type: "task"; task: GanttTask }"#;
