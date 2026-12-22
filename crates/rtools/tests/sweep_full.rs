//! The FULL implemented-sweep: every one of the 777 roster ids called with a
//! generic loopback argument bundle, in parallel, with a per-tool timeout,
//! producing a machine-readable report proving "every id dispatches to real
//! working logic".
//!
//! Run it explicitly (not part of the normal test pass):
//!
//! ```sh
//! RTOOLS_SWEEP_OUT=/tmp/sweep-report.json \
//!   cargo test -p rtools --test sweep_full -- --ignored --nocapture
//! ```
//!
//! The argument bundle covers the flags the roster's tools read (`arg` /
//! `arg_multi` ignore unknown flags, so the bundle is safe to hand to every
//! id). Targets stay on the loopback / localhost so the sweep is reproducible.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

use rtools::{all_tool_ids, category_of};

const ENG: &str = "ENG-SWEEP-FULL";
const PER_TOOL_BUDGET_MS: u64 = 90_000;
const THREADS: usize = 16;

struct Workspace {
    _dir: std::path::PathBuf,
    file: std::path::PathBuf,
    graph: std::path::PathBuf,
    playbook: std::path::PathBuf,
    har: std::path::PathBuf,
    log: std::path::PathBuf,
}

fn make_workspace() -> Workspace {
    let dir = std::env::temp_dir().join(format!("rtools-sweep-{}-{}", std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("sample.bin");
    // A tiny file with a recognizable magic so file-analysis tools have input.
    std::fs::write(&file, b"MZ\x90\x00sample\x1f\x8b\x08\x00payload-for-carvers\r\n\x89PNG\r\n\x1a\n").unwrap();
    let graph = dir.join("eng.json");
    std::fs::write(&graph, r#"{"eng":"ENG-SWEEP-FULL","tools":["t"],"stats":{"nodes":1,"edges":0,"findings":0},
"nodes":[{"id":"host:localhost","kind":"host","attrs":{}}],"edges":[],"findings":[]}"#).unwrap();
    let playbook = dir.join("playbook.txt");
    std::fs::write(&playbook, "# guided chain\nrc-dnsresolve --target localhost\nns-connectscan --target 127.0.0.1 --ports 9\n").unwrap();
    let har = dir.join("flow.har");
    std::fs::write(&har, r#"{"log":{"entries":[{"request":{"method":"GET","url":"http://127.0.0.1/"},"response":{"status":200,"headers":[],"content":{"text":"hi"}}}]}}"#).unwrap();
    let log = dir.join("auth.log");
    std::fs::write(&log, "Dec 18 03:14:15 host sshd[1]: Failed password for admin from 10.0.0.1 port 22 ssh2\n").unwrap();
    Workspace { _dir: dir, file, graph, playbook, har, log }
}

fn bundle(ws: &Workspace) -> Vec<String> {
    vec![
        "--target".into(), "127.0.0.1".into(),
        "--host".into(), "127.0.0.1".into(),
        "--domain".into(), "localhost".into(),
        "--url".into(), "http://127.0.0.1:9/".into(),
        "--endpoint".into(), "http://127.0.0.1:9/".into(),
        "--ports".into(), "9".into(),
        "--port".into(), "9".into(),
        "--file".into(), ws.file.to_string_lossy().into_owned(),
        "--path".into(), "/".into(),
        "--dir".into(), ws._dir.to_string_lossy().into_owned(),
        "--hash".into(), "356a192b7913b04c54574d18c28d46e6395428ab".into(),
        "--addr".into(), "bc1qw508d6qejxtdg4y5r3zarvary0c5xw7kv8f3t4".into(),
        "--string".into(), "sample string".into(),
        "--text".into(), "sample text".into(),
        "--graph".into(), ws.graph.to_string_lossy().into_owned(),
        "--playbook".into(), ws.playbook.to_string_lossy().into_owned(),
        "--har".into(), ws.har.to_string_lossy().into_owned(),
        "--logfile".into(), ws.log.to_string_lossy().into_owned(),
        "--user".into(), "operator".into(),
        "--numbers".into(), "3,1,4,1,5,9,2,6,5,3,5,8,9,7,9,3".into(),
        "--param".into(), "id".into(),
        "--query".into(), "select".into(),
        "--cidr".into(), "127.0.0.0/30".into(),
        "--spec".into(), ws.graph.to_string_lossy().into_owned(),
        "--a".into(), ws.graph.to_string_lossy().into_owned(),
        "--b".into(), ws.graph.to_string_lossy().into_owned(),
        "--baseline".into(), ws.graph.to_string_lossy().into_owned(),
        "--current".into(), ws.graph.to_string_lossy().into_owned(),
        "--node".into(), "host:localhost".into(),
        "--id".into(), "sample".into(),
        "--name".into(), "sample".into(),
        "--mode".into(), "safe".into(),
        "127.0.0.1".into(),
    ]
}

#[derive(serde::Serialize)]
struct Row {
    tool: String,
    category: String,
    ok: bool,
    timed_out: bool,
    ms: u128,
    ops: usize,
    nodes: usize,
    edges: usize,
    findings: usize,
    meta_ok: bool,
    valid_jsonl: bool,
    first_op: String,
    error: Option<String>,
}

fn sweep_one(tool: &str, args: &[String]) -> Row {
    let t0 = std::time::Instant::now();
    let cat = if tool.starts_with("rtools-") {
        "rtools".to_string()
    } else {
        category_of(tool).map(|c| c.id.to_string()).unwrap_or_default()
    };
    let mut row = Row {
        tool: tool.to_string(),
        category: cat,
        ok: false,
        timed_out: false,
        ms: 0,
        ops: 0,
        nodes: 0,
        edges: 0,
        findings: 0,
        meta_ok: false,
        valid_jsonl: false,
        first_op: String::new(),
        error: None,
    };
    match rtools::run_capture(tool, ENG, args) {
        Ok(ops) => {
            row.ms = t0.elapsed().as_millis();
            row.ops = ops.lines().count();
            let mut bad = false;
            let mut first = String::new();
            for (i, line) in ops.lines().enumerate() {
                match serde_json::from_str::<rtools::rtools_core::Op>(line) {
                    Ok(op) => {
                        if i == 0 {
                            first = serde_json::from_str::<serde_json::Value>(line)
                                .ok()
                                .and_then(|v| v.get("op").and_then(|o| o.as_str().map(String::from)))
                                .unwrap_or_default();
                            if let rtools::rtools_core::Op::Meta { tool: t, eng, .. } = &op {
                                row.meta_ok = t == tool && eng == ENG;
                            }
                        }
                        match op {
                            rtools::rtools_core::Op::Node { .. } => row.nodes += 1,
                            rtools::rtools_core::Op::Edge { .. } => row.edges += 1,
                            rtools::rtools_core::Op::Finding { .. } => row.findings += 1,
                            _ => {}
                        }
                    }
                    Err(e) => {
                        bad = true;
                        row.error = Some(format!("op line {i}: {e}"));
                        break;
                    }
                }
            }
            row.valid_jsonl = !bad && row.ops > 0;
            row.first_op = first;
            row.ok = row.valid_jsonl && row.meta_ok;
        }
        Err(e) => {
            row.ms = t0.elapsed().as_millis();
            row.error = Some(format!("run error: {e}"));
        }
    }
    row
}

/// Sweep with a hard per-tool timeout: the tool runs on a worker thread and a
/// missed deadline abandons it (the thread leaks; the report records it).
fn sweep_one_with_timeout(tool: String, args: Vec<String>) -> Row {
    let (tx, rx) = std::sync::mpsc::channel();
    let t = tool.clone();
    std::thread::spawn(move || {
        let row = sweep_one(&t, &args);
        let _ = tx.send(row);
    });
    match rx.recv_timeout(std::time::Duration::from_millis(PER_TOOL_BUDGET_MS)) {
        Ok(row) => row,
        Err(_) => Row {
            tool,
            category: "timeout".into(),
            ok: false,
            timed_out: true,
            ms: PER_TOOL_BUDGET_MS as u128,
            ops: 0,
            nodes: 0,
            edges: 0,
            findings: 0,
            meta_ok: false,
            valid_jsonl: false,
            first_op: String::new(),
            error: Some(format!("exceeded {}ms budget", PER_TOOL_BUDGET_MS)),
        },
    }
}

#[test]
#[ignore = "full 777-id sweep with args; run with --ignored (see module docs)"]
fn full_sweep_all_ids_with_args() {
    let ids = all_tool_ids();
    assert_eq!(ids.len(), 777);
    let ws = make_workspace();
    let args = bundle(&ws);

    let queue: Mutex<Vec<String>> = Mutex::new(ids.iter().map(|s| s.to_string()).collect());
    let done = AtomicUsize::new(0);
    let results: Mutex<Vec<Row>> = Mutex::new(Vec::new());

    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| loop {
                let tool = {
                    let mut q = queue.lock().unwrap();
                    q.pop()
                };
                let Some(tool) = tool else { break };
                let row = sweep_one_with_timeout(tool, args.clone());
                let n = done.fetch_add(1, Ordering::SeqCst) + 1;
                if n % 100 == 0 {
                    println!("  progress: {n}/{}", 777);
                }
                results.lock().unwrap().push(row);
            });
        }
    });

    let mut rows = results.into_inner().unwrap();
    rows.sort_by(|a, b| a.tool.cmp(&b.tool));

    let total = rows.len();
    let ok = rows.iter().filter(|r| r.ok).count();
    let timed_out = rows.iter().filter(|r| r.timed_out).count();
    let bad_jsonl: Vec<&Row> = rows.iter().filter(|r| !r.valid_jsonl && !r.timed_out).collect();
    let bad_meta: Vec<&Row> = rows.iter().filter(|r| r.valid_jsonl && !r.meta_ok).collect();
    let with_findings = rows.iter().filter(|r| r.findings > 0).count();
    let slowest: Vec<&Row> = rows.iter().filter(|r| r.ms > 10_000).collect();

    println!("== FULL SWEEP ==");
    println!("total {total}, ok {ok}, timed_out {timed_out}, findings-emitting tools {with_findings}");
    println!("bad jsonl: {}", bad_jsonl.len());
    for r in &bad_jsonl {
        println!("  {:40} {:?}", r.tool, r.error);
    }
    println!("bad meta: {}", bad_meta.len());
    for r in &bad_meta {
        println!("  {} first_op={}", r.tool, r.first_op);
    }
    println!("slow (>10s): {}", slowest.len());
    for r in &slowest {
        println!("  {:40} {:.1}s", r.tool, r.ms as f32 / 1000.0);
    }

    // Report artifact: JSON next to the run, or wherever RTOOLS_SWEEP_OUT says.
    let out_path = std::env::var("RTOOLS_SWEEP_OUT")
        .unwrap_or_else(|_| "target/rtools-sweep-report.json".into());
    let summary = serde_json::json!({
        "eng": ENG,
        "suite_version": rtools::rtools_core::util::SUITE_VERSION,
        "total_ids": total,
        "ok": ok,
        "timed_out": timed_out,
        "tools_emitting_findings": with_findings,
        "threads": THREADS,
        "per_tool_budget_ms": PER_TOOL_BUDGET_MS,
        "rows": rows,
    });
    if let Some(parent) = std::path::Path::new(&out_path).parent() {
        std::fs::create_dir_all(parent).ok();
    }
    std::fs::write(&out_path, serde_json::to_string_pretty(&summary).unwrap()).unwrap();
    println!("report written to {out_path}");

    // The final gate: every id dispatches to real logic that emits valid ops
    // under its own meta, inside the budget.
    assert_eq!(timed_out, 0, "tools over the {}ms budget", PER_TOOL_BUDGET_MS);
    assert!(bad_jsonl.is_empty(), "tools emitting invalid op streams");
    assert!(bad_meta.is_empty(), "tools whose first op is not their meta");
    assert_eq!(ok, total, "every id must produce a valid, meta-bound op stream");
}
