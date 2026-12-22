//! `rtools` — the rtools core CLI (stage-1) + CAT 22 graph/reporting tools.
//!
//! Subcommands:
//!   rtools ingest [FRAGMENTS...] -o <graph.json>   merge JSONL fragments
//!   rtools validate <GRAPH.json>                   evidence law + integrity
//!   rtools status <GRAPH.json>                     graph stats
//!   rtools report <GRAPH.json> [-o <report.md>]    CAT22 — markdown report
//!   rtools list                                    list CAT 22 tools
//!   rtools <tool> --eng <id> [...]                 any CAT 22 tool (registered)

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use rtools_core::{cat22_roster::TOOLS as CAT22_TOOLS, Graph, IngestError};

#[derive(Parser)]
#[command(name = "rtools", version, about = "rtools core CLI — graph model + ingest + reporting")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Merge JSONL fragment streams into one engagement graph.
    Ingest {
        #[arg(default_value = "-")]
        fragments: Vec<PathBuf>,
        #[arg(short, long, default_value = "-")]
        out: String,
    },
    /// Validate a merged graph (evidence law, integrity).
    Validate { graph: PathBuf },
    /// Print graph stats.
    Status { graph: PathBuf },
    /// CAT22 — render a Markdown engagement report from a merged graph.
    Report {
        graph: PathBuf,
        #[arg(short, long, default_value = "-")]
        out: String,
    },
    /// List the CAT 22 (Graph & Reporting) roster.
    List,
    /// Any other CAT 22 tool (registered; responds with its spec if not yet built).
    #[command(external_subcommand)]
    Other(Vec<String>),
}

fn run() -> Result<(), IngestError> {
    match Cli::parse().cmd {
        Cmd::Ingest { fragments, out } => {
            let mut g = Graph::new();
            let frags = if fragments.is_empty() { vec![PathBuf::from("-")] } else { fragments };
            g.ingest_paths(&frags)?;
            g.write_json(&out)?;
            if out != "-" {
                eprintln!(
                    "ingested: {} nodes, {} edges, {} findings (tools: {})",
                    g.nodes.len(), g.edges.len(), g.findings.len(),
                    g.seen_tools.iter().cloned().collect::<Vec<_>>().join(", ")
                );
            }
            Ok(())
        }
        Cmd::Validate { graph } => {
            let data = std::fs::read_to_string(&graph)?;
            let v: serde_json::Value = serde_json::from_str(&data)?;
            let stats = v.get("stats").cloned().unwrap_or_default();
            let node_ids: std::collections::HashSet<String> = v.get("nodes").and_then(|n| n.as_array())
                .map(|a| a.iter().filter_map(|n| n.get("id").and_then(|i| i.as_str()).map(String::from)).collect())
                .unwrap_or_default();
            let mut violations = 0;
            if let Some(fs) = v.get("findings").and_then(|f| f.as_array()) {
                for f in fs {
                    match f.get("evidence").and_then(|e| e.as_str()) {
                        Some(ev) if node_ids.contains(ev) => {}
                        ev => {
                            eprintln!("VIOLATION: finding {:?} -> missing evidence {:?}", f.get("id"), ev);
                            violations += 1;
                        }
                    }
                }
            }
            if violations == 0 { println!("valid ✓  stats: {stats}"); } else { println!("INVALID — {violations} violation(s); stats: {stats}"); }
            Ok(())
        }
        Cmd::Status { graph } => {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&graph)?)?;
            let eng = v.get("eng").and_then(|e| e.as_str()).unwrap_or("?");
            let tools = v.get("tools").and_then(|t| t.as_array())
                .map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect::<Vec<_>>().join(", "))
                .unwrap_or_default();
            let s = v.get("stats").cloned().unwrap_or_default();
            println!("engagement: {eng}\ntools:      {tools}\nstats:      {s}");
            Ok(())
        }
        Cmd::Report { graph, out } => {
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&graph)?)?;
            let eng = v.get("eng").and_then(|e| e.as_str()).unwrap_or("(unknown)");
            let stats = v.get("stats").cloned().unwrap_or_default();
            let tools = v.get("tools").and_then(|t| t.as_array())
                .map(|a| a.iter().filter_map(|t| t.as_str().map(String::from)).collect::<Vec<_>>().join(", "))
                .unwrap_or_default();
            let mut md = String::new();
            md.push_str(&format!("# Engagement Report — {eng}\n\n"));
            md.push_str(&format!("**Tools used:** {tools}\n\n"));
            md.push_str(&format!("**Stats:** {stats}\n\n"));
            if let Some(findings) = v.get("findings").and_then(|f| f.as_array()) {
                md.push_str(&format!("## Findings ({})\n\n", findings.len()));
                for f in findings {
                    let id = f.get("id").and_then(|i| i.as_str()).unwrap_or("?");
                    let title = f.get("title").and_then(|i| i.as_str()).unwrap_or("");
                    let sev = f.get("severity").and_then(|i| i.as_str()).unwrap_or("info");
                    let ev = f.get("evidence").and_then(|i| i.as_str()).unwrap_or("");
                    md.push_str(&format!("- **[{sev}]** {title}  \n  _(finding `{id}` · evidence `{ev}`)_\n"));
                }
            } else {
                md.push_str("## Findings\n\n_(none)_\n");
            }
            if out == "-" {
                println!("{md}");
            } else {
                std::fs::write(&out, md)?;
                eprintln!("report written to {out}");
            }
            Ok(())
        }
        Cmd::List => {
            use std::io::Write as _;
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            // A closed reader (`<bin> list | head`) exits quietly: no broken-pipe panic.
            if writeln!(out, "# rtools — CAT 22 Graph & Reporting (17 tools)").is_err() {
                return Ok(());
            }
            for (id, purpose, classic) in CAT22_TOOLS {
                if writeln!(out, "{id} — {purpose} (≈ {classic})").is_err() {
                    return Ok(());
                }
            }
            Ok(())
        }
        Cmd::Other(args) => {
            // args[0] = tool id; the rest is forwarded as tool args
            let tool = args.first().cloned().unwrap_or_default();
            let tool = if tool.starts_with("rtools-") { tool } else { format!("rtools-{tool}") };
            if !CAT22_TOOLS.iter().any(|(id, _, _)| id == &tool) {
                eprintln!("rtools: unknown tool id {tool} (run `rtools list` for the CAT 22 roster)");
                return Err(IngestError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "unknown tool id")));
            }
            let rest: Vec<String> = args.iter().skip(1).cloned().collect();
            let mut eng = String::new();
            let mut out: Option<String> = None;
            let mut i = 0;
            while i < rest.len() {
                match rest[i].as_str() {
                    "--eng" => { eng = rest.get(i + 1).cloned().unwrap_or_default(); i += 2; }
                    "--out" | "-o" => { out = rest.get(i + 1).cloned(); i += 2; }
                    _ => { i += 1; }
                }
            }
            Ok(rtools_core::cat22_impl::run_tool(&tool, &eng, &out, &rest)?)
        }
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        // Piped stdout closed early (`rtools report - | head`): quiet exit.
        Err(IngestError::Io(e)) if e.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(e) => { eprintln!("rtools: error: {e}"); ExitCode::FAILURE }
    }
}
