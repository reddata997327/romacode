//! Fragment contract + evidence law — the graph-native guarantees every tool
//! op stream must satisfy, enforced at `emit`, at `ingest`, and by `validate`.

use rtools::rtools_core::model::{EdgeKind, NodeKind, Op};
use rtools::rtools_core::{emit_finding, Graph};

fn frag(lines: &[String]) -> String {
    lines.join("\n") + "\n"
}

#[test]
fn ingest_dedups_nodes_edges_findings() {
    let f = frag(&[
        r#"{"op":"meta","tool":"t-a","version":"0.1.0","eng":"ENG-1"}"#.into(),
        r#"{"op":"node","id":"host:x.com","kind":"host","attrs":{"name":"x.com"}}"#.into(),
        r#"{"op":"node","id":"host:x.com","kind":"host","attrs":{"note":"again"}}"#.into(),
        r#"{"op":"node","id":"ip:1.2.3.4","kind":"ip","attrs":{}}"#.into(),
        r#"{"op":"edge","from":"host:x.com","to":"ip:1.2.3.4","kind":"resolves_to"}"#.into(),
        r#"{"op":"edge","from":"host:x.com","to":"ip:1.2.3.4","kind":"resolves_to"}"#.into(),
    ]);
    let mut g = Graph::new();
    g.ingest_reader(f.as_bytes()).unwrap();
    assert_eq!(g.nodes.len(), 2, "nodes dedup by id");
    assert_eq!(g.edges.len(), 1, "edges dedup by (from,to,kind)");
    let n = &g.nodes["host:x.com"];
    assert_eq!(n.attrs.get("note").and_then(|v| v.as_str()), Some("again"), "later attrs merge");
}

#[test]
fn evidence_law_enforced_at_emit_finding() {
    // emit_finding emits the evidence node + finding + evidenced_by edge, in
    // that order, as one atomic triple.
    let mut buf = Vec::new();
    emit_finding(
        &mut buf,
        "finding:E:001",
        "open resolver",
        Some("medium"),
        "evidence:E:001",
        serde_json::json!({"port": 53}),
        serde_json::json!({"probe": "v1"}),
    )
    .unwrap();
    let text = String::from_utf8(buf).unwrap();
    let mut lines = text.lines();
    let ev: Op = serde_json::from_str(lines.next().unwrap()).unwrap();
    let fi: Op = serde_json::from_str(lines.next().unwrap()).unwrap();
    let ed: Op = serde_json::from_str(lines.next().unwrap()).unwrap();
    assert!(matches!(&ev, Op::Node { kind: NodeKind::Evidence, .. }));
    match &fi {
        Op::Finding { id, evidence, severity, .. } => {
            assert_eq!(id, "finding:E:001");
            assert_eq!(evidence.as_deref(), Some("evidence:E:001"));
            assert_eq!(severity.as_deref(), Some("medium"));
        }
        other => panic!("expected finding, got {other:?}"),
    }
    match &ed {
        Op::Edge { from, to, kind, .. } => {
            assert_eq!((from.as_str(), to.as_str()), ("finding:E:001", "evidence:E:001"));
            assert_eq!(*kind, EdgeKind::EvidencedBy);
        }
        other => panic!("expected evidenced_by edge, got {other:?}"),
    }
}

#[test]
fn ingest_records_missing_evidence_as_a_warning_not_a_silent_merge() {
    let f = frag(&[
        r#"{"op":"meta","tool":"t-b","version":"0.1.0","eng":"ENG-1"}"#.into(),
        r#"{"op":"finding","id":"finding:E:9","title":"no evidence","severity":"low","evidence":"evidence:missing"}"#.into(),
    ]);
    let mut g = Graph::new();
    g.ingest_reader(f.as_bytes()).unwrap();
    assert!(
        g.warnings.iter().any(|w| w.contains("evidence law violation")),
        "warning must be recorded, got {:?}",
        g.warnings
    );
}

#[test]
fn merge_op_direct_is_a_hard_error_on_missing_evidence() {
    let mut g = Graph::new();
    let op: Op = serde_json::from_str(
        r#"{"op":"finding","id":"f","title":"t","evidence":"nope"}"#,
    )
    .unwrap();
    let err = g.merge_op(op).unwrap_err();
    assert!(
        format!("{err}").contains("evidence law violation"),
        "unexpected error: {err}"
    );
}

#[test]
fn finding_with_present_evidence_ingests_cleanly() {
    let f = frag(&[
        r#"{"op":"meta","tool":"t-c","version":"0.1.0","eng":"ENG-1"}"#.into(),
        r#"{"op":"node","id":"evidence:ok","kind":"evidence","attrs":{"probe":"p"}}"#.into(),
        r#"{"op":"finding","id":"finding:ok","title":"backed","severity":"info","evidence":"evidence:ok"}"#.into(),
        r#"{"op":"edge","from":"finding:ok","to":"evidence:ok","kind":"evidenced_by"}"#.into(),
    ]);
    let mut g = Graph::new();
    g.ingest_reader(f.as_bytes()).unwrap();
    assert!(g.warnings.is_empty(), "unexpected warnings: {:?}", g.warnings);
    assert_eq!(g.findings.len(), 1);
    assert!(g.evidence_ids.contains("evidence:ok"));
}

#[test]
fn graph_json_round_trip_carries_the_contract() {
    let f = frag(&[
        r#"{"op":"meta","tool":"t-d","version":"0.1.0","eng":"ENG-1"}"#.into(),
        r#"{"op":"node","id":"engagement:ENG-1","kind":"engagement","attrs":{"name":"ENG-1"}}"#.into(),
        r#"{"op":"node","id":"evidence:ok","kind":"evidence","attrs":{}}"#.into(),
        r#"{"op":"finding","id":"finding:ok","title":"backed","severity":"info","evidence":"evidence:ok"}"#.into(),
    ]);
    let mut g = Graph::new();
    g.ingest_reader(f.as_bytes()).unwrap();
    let json = g.to_json().unwrap();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["stats"]["nodes"].as_u64(), Some(2));
    assert_eq!(v["stats"]["findings"].as_u64(), Some(1));
    assert_eq!(v["eng"].as_str(), Some("ENG-1"));
    assert_eq!(v["tools"].as_array().unwrap().len(), 1);
    // Round trip: the export uses the contract's snake_case enums, and the
    // findings array is the plain Finding shape (no op envelope), which
    // reparses into the typed struct.
    let mut g2 = Graph::new();
    let node_lines = v["nodes"].as_array().unwrap()
        .iter()
        .map(|n| serde_json::to_string(n).unwrap())
        .collect::<Vec<_>>();
    for line in &node_lines {
        let node: serde_json::Value = serde_json::from_str(line).unwrap();
        let kind = node["kind"].as_str().expect("exported node carries a kind string");
        let _parsed: NodeKind = serde_json::from_str(&format!("\"{kind}\""))
            .unwrap_or_else(|e| panic!("exported kind {kind:?} must reparse: {e}"));
    }
    let findings = v["findings"].as_array().unwrap()
        .iter()
        .map(|n| serde_json::to_string(n).unwrap())
        .collect::<Vec<_>>();
    for line in &findings {
        let f: rtools::rtools_core::model::Finding = serde_json::from_str(line)
            .expect("exported finding reparses as a Finding");
        assert_eq!(f.evidence.as_deref(), Some("evidence:ok"));
    }
    let _ = &mut g2; // graph stays reusable for further merges
}

#[test]
fn unknown_kind_and_edge_names_are_rejected_by_the_parser() {
    // The contract's canonical enums are load-bearing: a typo'd kind must not
    // silently enter the graph.
    let bad_node = r#"{"op":"node","id":"x","kind":"definitely-not-a-kind"}"#;
    assert!(serde_json::from_str::<Op>(bad_node).is_err());
    let bad_edge = r#"{"op":"edge","from":"a","to":"b","kind":"not_an_edge"}"#;
    assert!(serde_json::from_str::<Op>(bad_edge).is_err());
}
