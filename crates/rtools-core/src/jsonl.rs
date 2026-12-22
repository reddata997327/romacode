//! JSONL op emitters. Tools stream these to stdout or `--out`; `rtools ingest` merges.
//!
//! The evidence law is enforced in [`emit_finding`]: it emits the evidence
//! node, the finding, and the `evidenced_by` edge together — a finding never
//! appears without backing evidence.
//!
//! Tool authors pass attributes as `serde_json::Value` objects, e.g.
//! `emit_node(&mut w, &host_id(h), NodeKind::Host, json!({"name": h}))`.

use std::io::{self, Write};

use crate::model::{Attrs, EdgeKind, NodeKind, Op};

/// Coerce a freeform JSON value into the typed attribute map.
fn to_attrs(v: serde_json::Value) -> Attrs {
    match v {
        serde_json::Value::Object(map) => map.into_iter().collect(),
        serde_json::Value::Null => Attrs::new(),
        other => {
            let mut a = Attrs::new();
            a.insert("value".into(), other);
            a
        }
    }
}

/// Write one op as a JSONL line.
pub fn write_op<W: Write>(w: &mut W, op: &Op) -> io::Result<()> {
    let mut line = serde_json::to_string(op)?;
    line.push('\n');
    w.write_all(line.as_bytes())
}

pub fn emit_meta<W: Write>(w: &mut W, tool: &str, version: &str, eng: &str) -> io::Result<()> {
    write_op(w, &Op::Meta {
        tool: tool.to_string(),
        version: version.to_string(),
        eng: eng.to_string(),
        ts: None,
    })
}

pub fn emit_node<W: Write, K: Into<NodeKind>>(
    w: &mut W,
    id: &str,
    kind: K,
    attrs: serde_json::Value,
) -> io::Result<()> {
    write_op(w, &Op::Node {
        id: id.to_string(),
        kind: kind.into(),
        attrs: to_attrs(attrs),
    })
}

pub fn emit_edge<W: Write, K: Into<EdgeKind>>(
    w: &mut W,
    from: &str,
    to: &str,
    kind: K,
    attrs: serde_json::Value,
) -> io::Result<()> {
    write_op(w, &Op::Edge {
        from: from.to_string(),
        to: to.to_string(),
        kind: kind.into(),
        attrs: to_attrs(attrs),
    })
}

/// Emit a finding WITH its required evidence node + `evidenced_by` edge.
pub fn emit_finding<W: Write>(
    w: &mut W,
    finding_id: &str,
    title: &str,
    severity: Option<&str>,
    evidence_id: &str,
    finding_attrs: serde_json::Value,
    evidence_attrs: serde_json::Value,
) -> io::Result<()> {
    emit_node(w, evidence_id, NodeKind::Evidence, evidence_attrs)?;
    write_op(w, &Op::Finding {
        id: finding_id.to_string(),
        title: title.to_string(),
        severity: severity.map(|s| s.to_string()),
        evidence: Some(evidence_id.to_string()),
        attrs: to_attrs(finding_attrs),
    })?;
    emit_edge(w, finding_id, evidence_id, EdgeKind::EvidencedBy, serde_json::Value::Null)?;
    Ok(())
}

// id builders
pub fn host_id(host: &str) -> String {
    format!("host:{host}")
}
pub fn ip_id(ip: &str) -> String {
    format!("ip:{ip}")
}
pub fn endpoint_id(host: &str, port: u16) -> String {
    format!("endpoint:{host}:{port}")
}
