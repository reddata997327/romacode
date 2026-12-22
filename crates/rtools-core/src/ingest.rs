//! Ingest engine — merge JSONL fragment streams into one engagement graph.
//!
//! `rtools ingest <fragments...> -o graph.json` reads op streams (files or stdin),
//! parses each line as an [`Op`], and merges:
//!   - nodes: dedup by `id` (later attrs win / merge)
//!   - edges: dedup by `(from, to, kind)`
//!   - findings: dedup by `id`
//! The result is a single `Graph` that can be exported as JSON.

use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::path::PathBuf;

use crate::model::{Attrs, EdgeKind, Finding, Node, Op};

#[derive(Debug)]
pub enum IngestError {
    Io(io::Error),
    Json(serde_json::Error),
    /// A finding was emitted without a backing evidence node.
    FindingWithoutEvidence { finding_id: String, evidence_id: String },
}

impl std::fmt::Display for IngestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IngestError::Io(e) => write!(f, "io: {e}"),
            IngestError::Json(e) => write!(f, "json: {e}"),
            IngestError::FindingWithoutEvidence { finding_id, evidence_id } => write!(
                f,
                "evidence law violation: finding {finding_id} references missing evidence node {evidence_id}"
            ),
        }
    }
}

impl std::error::Error for IngestError {}

impl From<io::Error> for IngestError {
    fn from(e: io::Error) -> Self {
        IngestError::Io(e)
    }
}
impl From<serde_json::Error> for IngestError {
    fn from(e: serde_json::Error) -> Self {
        IngestError::Json(e)
    }
}

/// The merged engagement graph.
#[derive(Debug, Default)]
pub struct Graph {
    pub eng: Option<String>,
    pub nodes: HashMap<String, Node>,
    pub edges: BTreeSet<(String, String, EdgeKind)>,
    pub edge_attrs: HashMap<(String, String, EdgeKind), Attrs>,
    pub findings: HashMap<String, Finding>,
    pub evidence_ids: BTreeSet<String>,
    pub seen_tools: BTreeSet<String>,
    pub warnings: Vec<String>,
}

impl Graph {
    pub fn new() -> Self {
        Self::default()
    }

    /// Merge a parsed op into the graph.
    pub fn merge_op(&mut self, op: Op) -> Result<(), IngestError> {
        match op {
            Op::Meta { tool, eng, ts, .. } => {
                self.eng = Some(eng.clone());
                self.seen_tools.insert(tool.clone());
                if ts.is_some() {
                    self.warnings.push(format!("meta ts ignored ({ts:?})"));
                }
                let _ = eng;
            }
            Op::Rtools { eng, .. } => {
                self.eng = Some(eng);
            }
            Op::Node { id, kind, attrs } => {
                self.evidence_ids.insert(id.clone());
                match self.nodes.get_mut(&id) {
                    Some(n) => {
                        for (k, v) in attrs {
                            n.attrs.insert(k, v);
                        }
                        if n.kind != kind {
                            self.warnings.push(format!(
                                "node {id} kind changed {} -> {}",
                                n.kind.as_str(),
                                kind.as_str()
                            ));
                            n.kind = kind;
                        }
                    }
                    None => {
                        self.nodes.insert(id.clone(), Node { id, kind, attrs });
                    }
                }
            }
            Op::Edge { from, to, kind, attrs } => {
                let key = (from, to, kind);
                if self.edges.insert(key.clone()) {
                    self.edge_attrs.insert(key, attrs);
                } else if !attrs.is_empty() {
                    let entry = self.edge_attrs.entry(key).or_default();
                    for (k, v) in attrs {
                        entry.insert(k, v);
                    }
                }
            }
            Op::Finding {
                id,
                title,
                severity,
                evidence,
                attrs,
            } => {
                if let Some(ref ev) = evidence {
                    if !self.evidence_ids.contains(ev) {
                        // evidence node must have been emitted earlier in this stream
                        return Err(IngestError::FindingWithoutEvidence {
                            finding_id: id,
                            evidence_id: ev.clone(),
                        });
                    }
                }
                self.findings.insert(id.clone(), Finding {
                    id,
                    title,
                    severity,
                    evidence,
                    attrs,
                });
            }
        }
        Ok(())
    }

    /// Ingest from any reader of JSONL lines.
    pub fn ingest_reader<R: Read>(&mut self, reader: R) -> Result<(), IngestError> {
        let buf = BufReader::new(reader);
        for line in buf.lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let op: Op = serde_json::from_str(trimmed)?;
            if let Err(e) = self.merge_op(op) {
                self.warnings.push(e.to_string());
            }
        }
        Ok(())
    }

    /// Ingest a set of fragment files (or stdin when path is `-`).
    pub fn ingest_paths(&mut self, paths: &[PathBuf]) -> Result<(), IngestError> {
        for p in paths {
            if p.to_string_lossy() == "-" {
                self.ingest_reader(io::stdin().lock())?;
            } else {
                let f = File::open(p)?;
                self.ingest_reader(f)?;
            }
        }
        Ok(())
    }

    /// Export the merged graph as a JSON document.
    pub fn to_json(&self) -> serde_json::Result<String> {
        let mut nodes: Vec<&Node> = self.nodes.values().collect();
        nodes.sort_by(|a, b| a.id.cmp(&b.id));
        let edges: Vec<serde_json::Value> = self
            .edges
            .iter()
            .map(|(from, to, kind)| {
                let mut o = serde_json::json!({
                    "from": from,
                    "to": to,
                    "kind": kind.as_str(),
                });
                if let Some(a) = self.edge_attrs.get(&(from.clone(), to.clone(), *kind)) {
                    if !a.is_empty() {
                        o.as_object_mut().unwrap().insert("attrs".to_string(), serde_json::to_value(a)?);
                    }
                }
                Ok::<_, serde_json::Error>(o)
            })
            .collect::<Result<_, _>>()?;
        let mut findings: Vec<&Finding> = self.findings.values().collect();
        findings.sort_by(|a, b| a.id.cmp(&b.id));
        let out = serde_json::json!({
            "eng": self.eng,
            "tools": self.seen_tools.iter().collect::<Vec<_>>(),
            "stats": {
                "nodes": self.nodes.len(),
                "edges": self.edges.len(),
                "findings": self.findings.len(),
                "evidence_nodes": self.evidence_ids.len(),
            },
            "nodes": nodes,
            "edges": edges,
            "findings": findings,
            "warnings": self.warnings,
        });
        serde_json::to_string_pretty(&out)
    }

    /// Write the graph JSON to a path (or stdout when `-`).
    pub fn write_json(&self, out: &str) -> Result<(), IngestError> {
        let json = self.to_json()?;
        if out == "-" {
            io::stdout().write_all(json.as_bytes())?;
            io::stdout().write_all(b"\n")?;
        } else {
            File::create(out)?.write_all(json.as_bytes())?;
        }
        Ok(())
    }
}
