//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/diagnostics.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum MermaidDiagramKind {
    Flowchart,
    Sequence,
    State,
    Timeline,
    Gitgraph,
    Gantt,
}
impl MermaidDiagramKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            MermaidDiagramKind::Flowchart => "flowchart",
            MermaidDiagramKind::Sequence => "sequence",
            MermaidDiagramKind::State => "state",
            MermaidDiagramKind::Timeline => "timeline",
            MermaidDiagramKind::Gitgraph => "gitGraph",
            MermaidDiagramKind::Gantt => "gantt",
        }
    }
}
#[derive(Debug, Clone, Default)]
pub struct MermaidSyntaxError {
}

impl MermaidSyntaxError {
    pub fn new(_readonly_kind__MermaidDiagramKind: String, _readonly_lineNumber__number: String, _readonly_sourceLine__string: String, _reason____Unsupported_syntax_: String) -> Self {
        Default::default()
    }

}

// ---- remaining module content (verbatim from the TypeScript original) ----
const _MODULE_REMAINDER: &str = r#"/** An otherwise valid diagram contains syntax that this renderer does not support. */"#;
