//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/timeline/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum TimelineDirection {
    Td,
    Lr,
}
impl TimelineDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            TimelineDirection::Td => "TD",
            TimelineDirection::Lr => "LR",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimelineSection {
    pub label: String,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimelinePeriod {
    pub period: String,
    pub events: Vec<String>,
}
pub type TimelineEntry = String /* { type: "section" */; // original: type TimelineEntry = { type: "section"
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimelineDiagram {
    pub direction: TimelineDirection,
    pub title: Option<String>,
    pub sections: Vec<TimelineSection>,
    pub periods: Vec<TimelinePeriod>,
    pub entries: Vec<TimelineEntry>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimelineDiagramRenderOptions {
    pub direction: Option<TimelineDirection>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum TimelineBaseCellStyle {
    Title,
    Section,
    Period,
    Spine,
    Event,
}
impl TimelineBaseCellStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            TimelineBaseCellStyle::Title => "title",
            TimelineBaseCellStyle::Section => "section",
            TimelineBaseCellStyle::Period => "period",
            TimelineBaseCellStyle::Spine => "spine",
            TimelineBaseCellStyle::Event => "event",
        }
    }
}
pub type TimelineFadeStep = String /* 1 | 2 | 3 */; // original: type TimelineFadeStep = 1 | 2 | 3
pub type TimelineSectionFadeStyle = String /* `sectionFade${TimelineFadeStep}` */; // original: type TimelineSectionFadeStyle = `sectionFade${TimelineFadeStep}`
pub type TimelinePeriodFadeStyle = String /* `periodFade${TimelineFadeStep}` */; // original: type TimelinePeriodFadeStyle = `periodFade${TimelineFadeStep}`
pub type TimelineCellStyle = String /* TimelineBaseCellStyle | TimelineSectionFadeStyle | TimelinePeriodFadeStyle */; // original: type TimelineCellStyle = TimelineBaseCellStyle | TimelineSectionFadeStyle | TimelinePeriodFadeStyle

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"section: TimelineSection } | { type: "period"; period: TimelinePeriod }"#;
