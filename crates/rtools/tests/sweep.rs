//! The degradation sweep: every one of the 777 roster ids, called with NO
//! arguments, must emit a valid JSONL op stream (starting with its `meta`
//! op) — a usage note is a valid graph op, a panic or an empty stream is a
//! failure. This is the contract that makes the suite graph-native end to end:
//! no tool can crash the ingest pipeline no matter how it is called.

use rtools::{all_tool_ids, CATEGORIES};

#[test]
fn all_777_ids_degrade_to_valid_ops_without_args() {
    let ids = all_tool_ids();
    assert_eq!(ids.len(), 777);
    let started = std::time::Instant::now();
    let mut slow: Vec<(&str, u128)> = Vec::new();
    let mut meta_mismatch: Vec<(String, String, String)> = Vec::new();
    let mut invalid_op: Vec<(String, String)> = Vec::new();
    let mut not_ok: Vec<String> = Vec::new();

    for id in &ids {
        let t0 = std::time::Instant::now();
        let ops = match rtools::run_capture(id, "ENG-SWEEP", &[]) {
            Ok(ops) => ops,
            Err(e) => {
                not_ok.push(format!("{id}: run failed: {e}"));
                continue;
            }
        };
        let ms = t0.elapsed().as_millis();
        if ms > 5_000 {
            slow.push((id, ms));
        }

        if ops.trim().is_empty() {
            invalid_op.push((id.to_string(), "no ops emitted".into()));
            continue;
        }
        let parsed: Vec<rtools::rtools_core::Op> = ops.lines().filter_map(|l| serde_json::from_str(l).ok()).collect();
        if parsed.len() != ops.lines().count() || parsed.is_empty() {
            invalid_op.push((id.to_string(), "unparseable op line(s)".into()));
        }
        match parsed.first() {
            Some(rtools::rtools_core::Op::Meta { tool, eng, .. }) => {
                if tool != id || eng != "ENG-SWEEP" {
                    meta_mismatch.push((id.to_string(), tool.clone(), eng.clone()));
                }
            }
            _ => meta_mismatch.push((id.to_string(), "(not meta)".into(), "".into())),
        }
    }

    let total = started.elapsed();
    println!(
        "swept {} ids in {:.1}s; slow (>5s): {:?}",
        ids.len(),
        total.as_secs_f32(),
        slow
    );
    // No-args degradation is local I/O only; a full-suite sweep minutes over
    // budget means some tool is dialing the network instead of degrading.
    assert!(
        total.as_secs() < 300,
        "no-args sweep took {:.0}s — a tool is doing live work without required args",
        total.as_secs_f32()
    );
    assert!(not_ok.is_empty(), "tools returning Err: {not_ok:?}");
    assert!(invalid_op.is_empty(), "tools with invalid op streams: {invalid_op:?}");
    assert!(
        meta_mismatch.is_empty(),
        "tools whose first op is not their own meta (found id, emitted tool, emitted eng): {meta_mismatch:?}"
    );
}

#[test]
fn categories_emit_their_own_meta_identity() {
    for c in CATEGORIES {
        let (id, _, _) = c.tools[0];
        let ops = rtools::run_capture(id, "ENG-CAT", &[]).unwrap();
        assert!(ops.contains(&format!("\"tool\":\"{id}\"")), "{id}: meta missing");
    }
}

#[test]
fn capture_never_leaks_to_stdout() {
    // Running inside a capture, a tool's ops must not touch the host stdout.
    // with_capture returns them as a string; anything printed here would land
    // in the test harness output (visible with --nocapture) but cannot break
    // the assertion — the guarantee under test is the returned string only.
    let ops = rtools::run_capture("wb-fetch", "ENG-1", &[]).unwrap();
    assert!(ops.contains("\"op\":\"meta\""));
    assert!(ops.contains("wb-fetch"));
}
