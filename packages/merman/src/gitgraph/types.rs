//! Rust counterpart of the TypeScript module `romacode/packages/merman/src/gitgraph/types.rs`.
//! Same module identity, names and responsibilities; Rust semantics.

#![allow(dead_code, unused_variables, unused_imports, non_upper_case_globals, non_snake_case)]

#[derive(Debug, Clone, PartialEq)]
pub enum GitGraphDirection {
    Lr,
    Tb,
    Bt,
}
impl GitGraphDirection {
    pub fn as_str(&self) -> &'static str {
        match self {
            GitGraphDirection::Lr => "LR",
            GitGraphDirection::Tb => "TB",
            GitGraphDirection::Bt => "BT",
        }
    }
}
#[derive(Debug, Clone, PartialEq)]
pub enum GitGraphCommitType {
    Normal,
    Reverse,
    Highlight,
}
impl GitGraphCommitType {
    pub fn as_str(&self) -> &'static str {
        match self {
            GitGraphCommitType::Normal => "NORMAL",
            GitGraphCommitType::Reverse => "REVERSE",
            GitGraphCommitType::Highlight => "HIGHLIGHT",
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GitGraphBranch {
    pub name: String,
    pub order: Option<f64>,
    pub head: Option<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GitGraphCommit {
    pub id: String,
    pub message: Option<String>,
    pub tags: Vec<String>,
    pub type: GitGraphCommitType,
    pub branch: String,
    pub parents: Vec<String>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GitGraphDiagram {
    pub direction: GitGraphDirection,
    pub branches: Vec<GitGraphBranch>,
    pub commits: Vec<GitGraphCommit>,
}
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GitGraphDiagramRenderOptions {
    pub direction: Option<GitGraphDirection>,
}
pub type GitGraphCellStyle = String /* | `branch${0 | 1 | 2 | 3 | 4 | 5 | 6 | 7}`
  | "commit"
  | "merge"
  | "highlight"
  | "reverse"
  | "label" */; // original: type GitGraphCellStyle = | `branch${0 | 1 | 2 | 3 | 4 | 5 | 6 | 7}`
  | "commit"
  | "merge"
  | "highlight"
  | "reverse"
  | "label"
