//! Representative live-loopback runs: the deepest tools in each engine family,
//! driven against 127.0.0.1 / localhost so the whole suite verifies offline and
//! deterministically. Remote behavior (real DNS, real HTTP) belongs to
//! operator engagements; the contract under test here is that every engine
//! path emits valid ops and honors the evidence law on findings.

fn assert_valid_stream(tool: &str, args: &[String]) -> String {
    let ops = rtools::run_capture(tool, "ENG-LOOP", args)
        .unwrap_or_else(|e| panic!("{tool}: run failed: {e}"));
    assert!(!ops.trim().is_empty(), "{tool}: no ops for args {args:?}");
    for line in ops.lines() {
        let op: rtools::rtools_core::Op = serde_json::from_str(line)
            .unwrap_or_else(|e| panic!("{tool}: invalid op line: {e}\n{line}"));
        if let rtools::rtools_core::Op::Meta { tool: t, eng, .. } = &op {
            assert_eq!(t, tool);
            assert_eq!(eng, "ENG-LOOP");
        }
    }
    ops
}

#[test]
fn dns_engine_resolves_localhost() {
    let ops = assert_valid_stream("rc-dnsresolve", &[
        "--target".into(), "localhost".into(),
    ]);
    // localhost must produce an ip node on any resolver stack.
    assert!(
        ops.contains("127.0.0.1") || ops.contains("::1"),
        "expected the loopback address in the op stream: {ops}"
    );
    assert!(ops.contains("resolves_to"), "expected a resolves_to edge: {ops}");
}

#[test]
fn tcp_engine_connect_scans_a_closed_loopback_port() {
    let ops = assert_valid_stream("ns-connectscan", &[
        "--target".into(), "127.0.0.1".into(),
        "--ports".into(), "9".into(),
    ]);
    assert!(ops.contains("127.0.0.1"), "target host/ip must appear: {ops}");
}

#[test]
fn http_engine_handles_a_dead_endpoint_without_crashing() {
    // Port 9 (discard) is closed in the sandbox: the fetch must degrade to a
    // note/error op, never panic and never emit a finding without evidence.
    let ops = assert_valid_stream("wb-fetch", &[
        "--url".into(), "http://127.0.0.1:9/".into(),
    ]);
    assert!(ops.contains("\"op\":\"meta\""));
}

#[test]
fn evidence_law_holds_on_every_finding_of_the_loopback_set() {
    let cases: Vec<(&str, Vec<String>)> = vec![
        ("rc-dnsresolve", vec!["--target".into(), "localhost".into()]),
        ("ns-connectscan", vec!["--target".into(), "127.0.0.1".into(), "--ports".into(), "9".into()]),
        ("wb-fetch", vec!["--url".into(), "http://127.0.0.1:9/".into()]),
        ("pw-hashid", vec!["--hash".into(), "356a192b7913b04c54574d18c28d46e6395428ab".into()]),
        ("ev-stringobf", vec!["--string".into(), "hello world".into()]),
        ("bc-addrvalidate", vec!["--addr".into(), "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4".into()]),
        ("ma-signature", vec!["--file".into(), "/bin/true".into()]),
        ("cx-rngaudit", vec!["--numbers".into(), "1,2,3,4,5,6,7,8".into()]),
    ];
    for (tool, args) in cases {
        let ops = assert_valid_stream(tool, &args);
        // Every finding line must reference an evidence node emitted in the
        // same stream (the law, checked at the fragment level).
        let node_ids: Vec<String> = ops.lines()
            .filter_map(|l| serde_json::from_str::<rtools::rtools_core::Op>(l).ok())
            .filter_map(|op| match op {
                rtools::rtools_core::Op::Node { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        for line in ops.lines() {
            if let Ok(rtools::rtools_core::Op::Finding { id, evidence, .. }) =
                serde_json::from_str::<rtools::rtools_core::Op>(line)
            {
                if let Some(ev) = evidence {
                    assert!(
                        node_ids.iter().any(|n| n == &ev),
                        "{tool}: finding {id} references evidence {ev} that was never emitted"
                    );
                }
            }
        }
    }
}

#[test]
fn playbook_registers_known_ids_and_flags_unknowns() {
    let mut pb = std::env::temp_dir();
    pb.push(format!("rtools-pb-{}.txt", std::process::id()));
    std::fs::write(&pb, "rc-dnsresolve\nns-connectscan\nzz-not-a-tool\n").unwrap();
    let ops = assert_valid_stream("rtools-playbook-run", &[
        "--playbook".into(), pb.to_string_lossy().into_owned(),
    ]);
    std::fs::remove_file(&pb).ok();
    let rc_step = ops.lines().find(|l| l.contains("\"step\":1")).expect("step 1 note");
    assert!(rc_step.contains("\"registered\":true"), "rc-dnsresolve must be registered: {rc_step}");
    let zz_step = ops.lines().find(|l| l.contains("\"tool\":\"zz-not-a-tool\"")).expect("unknown step");
    assert!(zz_step.contains("\"registered\":false"), "zz-not-a-tool must not be registered: {zz_step}");
}

#[test]
fn graph_tooling_ingests_status_and_reports_a_merged_graph() {
    // A realistic merge: three fragments from different categories, one
    // finding with evidence, all through the in-process ingest.
    let frag1 = rtools::run_capture("rc-dnsresolve", "ENG-1", &[
        "--target".into(), "localhost".into(),
    ])
    .unwrap();
    let frag2 = rtools::run_capture("ns-connectscan", "ENG-1", &[
        "--target".into(), "127.0.0.1".into(), "--ports".into(), "9".into(),
    ])
    .unwrap();
    let frag3 = rtools::run_capture("pw-hashid", "ENG-1", &[
        "--hash".into(), "356a192b7913b04c54574d18c28d46e6395428ab".into(),
    ])
    .unwrap();
    let merged = format!("{frag1}{frag2}{frag3}");
    let graph = rtools::ingest(&merged).unwrap();
    let v: serde_json::Value = serde_json::from_str(&graph).unwrap();
    let tools = v["tools"].as_array().unwrap();
    assert_eq!(tools.len(), 3, "three tool fragments merged: {tools:?}");
    assert!(v["stats"]["nodes"].as_u64().unwrap() >= 3, "graph has merged nodes");
    assert_eq!(v["warnings"].as_array().map(|a| a.len()), Some(0), "clean merge, no warnings");
}
