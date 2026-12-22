//! CLI end-to-end: the four core commands against real fragment files, through
//! the `rtools` binary this package builds (`CARGO_BIN_EXE_rtools`).
//!
//! Covers the operator flow from the README: run tools → merge fragments →
//! status → validate → report.

use std::path::PathBuf;
use std::process::Command;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_rtools")
}

struct TempDir(std::path::PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "rtools-cli-{}-{}",
            std::process::id(),
            tag
        ));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn p(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn run_cli(args: &[&str]) -> (String, String, bool) {
    let out = Command::new(bin()).args(args).output().expect("rtools binary runs");
    (
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
        out.status.success(),
    )
}

#[test]
fn ingest_status_validate_report_end_to_end() {
    let td = TempDir::new("e2e");
    let f1 = td.p("f1.jsonl");
    let f2 = td.p("f2.jsonl");
    let graph = td.p("eng.json");
    let report = td.p("report.md");

    // Two tool fragments (DNS resolves localhost; a hash-id note), written as
    // the binaries would emit them.
    std::fs::write(
        &f1,
        concat!(
            r#"{"op":"meta","tool":"rc-dnsresolve","version":"0.1.0","eng":"ENG-CLI"}"#, "\n",
            r#"{"op":"node","id":"host:localhost","kind":"host","attrs":{"name":"localhost"}}"#, "\n",
            r#"{"op":"node","id":"ip:127.0.0.1","kind":"ip","attrs":{}}"#, "\n",
            r#"{"op":"edge","from":"host:localhost","to":"ip:127.0.0.1","kind":"resolves_to"}"#, "\n",
        ),
    )
    .unwrap();
    std::fs::write(
        &f2,
        concat!(
            r#"{"op":"meta","tool":"pw-hashid","version":"0.1.0","eng":"ENG-CLI"}"#, "\n",
            r#"{"op":"node","id":"evidence:hashid","kind":"evidence","attrs":{"algo":"SHA-1"}}"#, "\n",
            r#"{"op":"finding","id":"finding:hashid","title":"SHA-1 digest supplied","severity":"info","evidence":"evidence:hashid"}"#, "\n",
            r#"{"op":"edge","from":"finding:hashid","to":"evidence:hashid","kind":"evidenced_by"}"#, "\n",
        ),
    )
    .unwrap();

    // ingest both fragments
    let (out, err, ok) = run_cli(&[
        "ingest",
        f1.to_str().unwrap(),
        f2.to_str().unwrap(),
        "-o",
        graph.to_str().unwrap(),
    ]);
    assert!(ok, "ingest failed: {err}");
    assert!(out.is_empty(), "file output mode prints nothing to stdout: {out}");
    assert!(err.contains("3 nodes"), "stderr summary mentions nodes: {err}");
    assert!(err.contains("1 findings"), "stderr summary mentions findings: {err}");
    assert!(err.contains("rc-dnsresolve") && err.contains("pw-hashid"), "tools listed: {err}");

    // status
    let (out, _, ok) = run_cli(&["status", graph.to_str().unwrap()]);
    assert!(ok);
    assert!(out.contains("engagement: ENG-CLI"), "{out}");
    assert!(out.contains("\"nodes\":3"), "{out}");

    // validate — the evidence law gate
    let (out, _, ok) = run_cli(&["validate", graph.to_str().unwrap()]);
    assert!(ok);
    assert!(out.contains("valid"), "{out}");
    assert!(!out.contains("VIOLATION"), "{out}");

    // report
    let (out, err, ok) = run_cli(&["report", graph.to_str().unwrap(), "-o", report.to_str().unwrap()]);
    assert!(ok, "report failed: {err}");
    assert!(out.is_empty());
    let md = std::fs::read_to_string(&report).unwrap();
    assert!(md.contains("# Engagement Report — ENG-CLI"), "{md}");
    assert!(md.contains("SHA-1 digest supplied"), "finding in report: {md}");
    assert!(md.contains("evidence:hashid"), "evidence id in report: {md}");
}

#[test]
fn validate_flags_a_missing_evidence_reference() {
    let td = TempDir::new("validate");
    let graph = td.p("bad.json");
    std::fs::write(
        &graph,
        r#"{"eng":"ENG-BAD","tools":["t"],"stats":{"nodes":0,"edges":0,"findings":1},
"nodes":[],"edges":[],
"findings":[{"id":"f1","title":"no evidence","severity":"high","evidence":"evidence:never-emitted"}]}"#,
    )
    .unwrap();
    let (out, err, ok) = run_cli(&["validate", graph.to_str().unwrap()]);
    assert!(ok, "validate exits 0 even when reporting violations: {err}");
    assert!(out.contains("INVALID"), "{out}");
    assert!(err.contains("VIOLATION"), "{err}");
    assert!(err.contains("evidence:never-emitted"), "{err}");
}

#[test]
fn unknown_tool_replies_with_a_usage_note_and_nonzero_exit() {
    // The CLI resolves CAT 22 ids via the external subcommand; an unknown id
    // still degrades gracefully (note op) but the binary signals failure.
    let (out, err, ok) = run_cli(&["nope-unknown", "--eng", "ENG-1"]);
    assert!(!ok, "unknown CAT 22 id must not exit 0");
    assert!(out.is_empty(), "no ops for an unknown id: {out}");
    assert!(err.contains("unknown tool id"), "{err}");
    assert!(err.contains("rtools list"), "{err}");
}
